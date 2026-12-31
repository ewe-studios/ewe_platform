//! Stream framing encoder and incremental decoder for JavaScript Object Notation
//! Remote Procedure Call (JSON-RPC) 2.0 messages.

use crate::error::JsonRpcCodecError;
use crate::message::{JsonRpcDialect, JsonRpcMessage};

/// Wire framing mode for JSON-RPC 2.0 byte streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JsonRpcFramingMode {
    /// Newline-delimited JSON objects terminated by `\n` or `\r\n`.
    #[default]
    Ndjson,
    /// Header-prefixed `Content-Length: <n>\r\n\r\n<body>` frames.
    ContentLength,
}

/// Encodes JSON-RPC 2.0 messages using a selected [`JsonRpcFramingMode`].
pub struct FrameEncoder;

impl FrameEncoder {
    /// Serializes and frames `message`. Rejects payloads larger than `max_frame_bytes`.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FrameTooLarge`] or [`JsonRpcCodecError::FramingError`].
    pub fn encode(
        framing: JsonRpcFramingMode,
        message: &JsonRpcMessage,
        max_frame_bytes: usize,
    ) -> Result<Vec<u8>, JsonRpcCodecError> {
        let payload = message.to_json_bytes()?;
        if payload.len() > max_frame_bytes {
            return Err(JsonRpcCodecError::FrameTooLarge {
                actual: payload.len(),
                limit: max_frame_bytes,
            });
        }
        match framing {
            JsonRpcFramingMode::Ndjson => {
                let mut framed = Vec::with_capacity(payload.len() + 1);
                framed.extend_from_slice(&payload);
                framed.push(b'\n');
                Ok(framed)
            }
            JsonRpcFramingMode::ContentLength => {
                let header = format!("Content-Length: {}\r\n\r\n", payload.len());
                let mut framed = Vec::with_capacity(header.len() + payload.len());
                framed.extend_from_slice(header.as_bytes());
                framed.extend_from_slice(&payload);
                Ok(framed)
            }
        }
    }
}

/// Incremental streaming frame decoder for JSON-RPC 2.0 byte streams.
///
/// Handles arbitrary chunk boundaries. Rejects oversized lines or headers before full buffering.
#[derive(Debug)]
pub struct IncrementalFrameDecoder {
    framing: JsonRpcFramingMode,
    max_frame_bytes: usize,
    dialect: JsonRpcDialect,
    buffer: Vec<u8>,
    expected_content_length: Option<usize>,
}

impl IncrementalFrameDecoder {
    /// Creates a decoder bounded by `max_frame_bytes` using [`JsonRpcDialect::Strict2_0`].
    #[must_use]
    pub fn new(framing: JsonRpcFramingMode, max_frame_bytes: usize) -> Self {
        Self::new_with_dialect(framing, max_frame_bytes, JsonRpcDialect::Strict2_0)
    }

    /// Creates a decoder bounded by `max_frame_bytes` using `dialect`.
    #[must_use]
    pub fn new_with_dialect(
        framing: JsonRpcFramingMode,
        max_frame_bytes: usize,
        dialect: JsonRpcDialect,
    ) -> Self {
        Self {
            framing,
            max_frame_bytes,
            dialect,
            buffer: Vec::new(),
            expected_content_length: None,
        }
    }

    /// Feeds wire bytes and extracts zero or more complete JSON-RPC 2.0 messages.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FrameTooLarge`], [`JsonRpcCodecError::FramingError`], or
    /// [`JsonRpcCodecError::ProtocolViolation`].
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<JsonRpcMessage>, JsonRpcCodecError> {
        if chunk.is_empty() {
            return Ok(Vec::new());
        }
        self.buffer.extend_from_slice(chunk);
        match self.framing {
            JsonRpcFramingMode::Ndjson => self.drain_ndjson(),
            JsonRpcFramingMode::ContentLength => self.drain_content_length(),
        }
    }

    /// Returns the count of buffered trailing bytes awaiting frame completion.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    fn drain_ndjson(&mut self) -> Result<Vec<JsonRpcMessage>, JsonRpcCodecError> {
        let mut messages = Vec::new();
        loop {
            if let Some(newline_pos) = self.buffer.iter().position(|&b| b == b'\n') {
                let mut line_end = newline_pos;
                if line_end > 0 && self.buffer[line_end - 1] == b'\r' {
                    line_end -= 1;
                }
                if line_end > self.max_frame_bytes {
                    self.buffer.clear();
                    return Err(JsonRpcCodecError::FrameTooLarge {
                        actual: line_end,
                        limit: self.max_frame_bytes,
                    });
                }
                let line = self.buffer[..line_end].to_vec();
                self.buffer.drain(..=newline_pos);
                let trimmed = trim_ascii_bytes(&line);
                if trimmed.is_empty() {
                    continue;
                }
                messages.push(JsonRpcMessage::from_json_slice_with_dialect(
                    trimmed,
                    self.dialect,
                )?);
            } else {
                if self.buffer.len() > self.max_frame_bytes {
                    let actual = self.buffer.len();
                    self.buffer.clear();
                    return Err(JsonRpcCodecError::FrameTooLarge {
                        actual,
                        limit: self.max_frame_bytes,
                    });
                }
                break;
            }
        }
        Ok(messages)
    }

    fn drain_content_length(&mut self) -> Result<Vec<JsonRpcMessage>, JsonRpcCodecError> {
        let mut messages = Vec::new();
        loop {
            if let Some(body_len) = self.expected_content_length {
                if self.buffer.len() < body_len {
                    break;
                }
                let body = self.buffer[..body_len].to_vec();
                self.buffer.drain(..body_len);
                self.expected_content_length = None;
                messages.push(JsonRpcMessage::from_json_slice_with_dialect(
                    &body,
                    self.dialect,
                )?);
                continue;
            }

            let Some(header_end) = find_header_terminator(&self.buffer) else {
                if self.buffer.len() > self.max_frame_bytes {
                    let actual = self.buffer.len();
                    self.buffer.clear();
                    return Err(JsonRpcCodecError::FrameTooLarge {
                        actual,
                        limit: self.max_frame_bytes,
                    });
                }
                break;
            };

            let header_bytes = &self.buffer[..header_end];
            let Ok(header_str) = std::str::from_utf8(header_bytes) else {
                let err = std::str::from_utf8(header_bytes).unwrap_err();
                self.buffer.clear();
                return Err(JsonRpcCodecError::FramingError {
                    message: format!("non-UTF-8 Content-Length header: {err}"),
                });
            };
            let length = match parse_content_length(header_str) {
                Ok(length) => length,
                Err(error) => {
                    self.buffer.clear();
                    return Err(error);
                }
            };
            if length > self.max_frame_bytes {
                self.buffer.clear();
                return Err(JsonRpcCodecError::FrameTooLarge {
                    actual: length,
                    limit: self.max_frame_bytes,
                });
            }
            self.buffer.drain(..header_end + 4);
            self.expected_content_length = Some(length);
        }
        Ok(messages)
    }
}

fn trim_ascii_bytes(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(start, |idx| idx + 1);
    &bytes[start..end]
}

fn find_header_terminator(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}

fn parse_content_length(headers: &str) -> Result<usize, JsonRpcCodecError> {
    for line in headers.split("\r\n") {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            let trimmed = value.trim();
            return trimmed
                .parse::<usize>()
                .map_err(|error| JsonRpcCodecError::FramingError {
                    message: format!("invalid Content-Length value '{trimmed}': {error}"),
                });
        }
    }
    Err(JsonRpcCodecError::FramingError {
        message: String::from("missing Content-Length header"),
    })
}
