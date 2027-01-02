//! Incremental streaming parser for `multipart/form-data` bodies.
//!
//! [`MultipartStreamParser`] parses boundary-delimited streams chunk by chunk
//! without buffering the entire body. It retains only a small lookahead window
//! to detect boundaries split across chunk edges and enforces [`MultipartLimits`]
//! immediately as bytes arrive.

use derive_more::{Display, Error};

/// Configurable limits for [`MultipartStreamParser`].
///
/// Defaults align with Go `net/http` (`ParseMultipartForm` 32 MiB total) and
/// nginx header caps (16 KiB per part header block).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MultipartLimits {
    /// Maximum bytes allowed in one part's header block (default: 16 KiB).
    pub max_part_headers_bytes: usize,
    /// Maximum number of parts in one multipart stream (default: 64).
    pub max_parts: usize,
    /// Maximum body bytes allowed in a single part (default: 8 MiB).
    pub max_field_bytes: usize,
    /// Maximum total bytes accepted across the entire stream (default: 32 MiB).
    pub max_total_bytes: usize,
}

impl Default for MultipartLimits {
    fn default() -> Self {
        Self {
            max_part_headers_bytes: 16 * 1024,
            max_parts: 64,
            max_field_bytes: 8 * 1024 * 1024,
            max_total_bytes: 32 * 1024 * 1024,
        }
    }
}

impl MultipartLimits {
    /// Set the maximum header block bytes per part.
    #[must_use]
    pub fn with_max_part_headers_bytes(mut self, max: usize) -> Self {
        self.max_part_headers_bytes = max;
        self
    }

    /// Set the maximum number of parts.
    #[must_use]
    pub fn with_max_parts(mut self, max: usize) -> Self {
        self.max_parts = max;
        self
    }

    /// Set the maximum body bytes per part.
    #[must_use]
    pub fn with_max_field_bytes(mut self, max: usize) -> Self {
        self.max_field_bytes = max;
        self
    }

    /// Set the maximum total bytes across the stream.
    #[must_use]
    pub fn with_max_total_bytes(mut self, max: usize) -> Self {
        self.max_total_bytes = max;
        self
    }
}

/// Parsed headers for one multipart part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultipartPartHeader {
    /// Form field name from `Content-Disposition`.
    pub name: String,
    /// Optional file name from `Content-Disposition`.
    pub filename: Option<String>,
    /// Optional `Content-Type` header value.
    pub content_type: Option<String>,
    /// All parsed `(name, value)` headers for this part.
    pub headers: Vec<(String, String)>,
}

/// Incremental event emitted by [`MultipartStreamParser`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MultipartEvent {
    /// A new part started with these parsed headers.
    PartStart(MultipartPartHeader),
    /// A chunk of body bytes for the active part.
    PartChunk(Vec<u8>),
    /// The active part ended.
    PartEnd,
}

/// Errors returned by [`MultipartStreamParser`].
#[derive(Clone, Debug, PartialEq, Eq, Display, Error)]
pub enum MultipartParseError {
    /// The boundary string is empty or invalid.
    #[display("invalid multipart boundary: {_0}")]
    InvalidBoundary(#[error(not(source))] String),
    /// Part headers could not be parsed.
    #[display("malformed multipart header: {_0}")]
    MalformedHeader(#[error(not(source))] String),
    /// A part did not include a valid `Content-Disposition` name.
    #[display("missing Content-Disposition name parameter")]
    MissingContentDisposition,
    /// The stream exceeded [`MultipartLimits::max_parts`].
    #[display("multipart part count exceeded limit of {max}")]
    MaxPartsExceeded { max: usize },
    /// A part header block exceeded [`MultipartLimits::max_part_headers_bytes`].
    #[display("multipart part header bytes exceeded limit of {max}")]
    MaxPartHeadersBytesExceeded { max: usize },
    /// A single part body exceeded [`MultipartLimits::max_field_bytes`].
    #[display("multipart field bytes exceeded limit of {max}")]
    MaxFieldBytesExceeded { max: usize },
    /// The total stream exceeded [`MultipartLimits::max_total_bytes`].
    #[display("multipart total bytes exceeded limit of {max}")]
    MaxTotalBytesExceeded { max: usize },
    /// The stream ended before the closing `--boundary--` delimiter.
    #[display("unexpected end of multipart stream")]
    UnexpectedEof,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParserState {
    /// Searching for the initial `--<boundary>`.
    Preamble,
    /// Just consumed `--<boundary>`; expecting `\r\n` (next part) or `--` (end).
    AfterBoundary,
    /// Reading part headers until `\r\n\r\n`.
    Headers,
    /// Streaming part body bytes until `\r\n--<boundary>`.
    Body,
    /// Closing `--<boundary>--` observed.
    Done,
}

/// Streaming incremental parser for `multipart/form-data`.
#[derive(Debug)]
pub struct MultipartStreamParser {
    first_delimiter: Vec<u8>,
    body_delimiter: Vec<u8>,
    limits: MultipartLimits,
    state: ParserState,
    buf: Vec<u8>,
    parts_seen: usize,
    total_bytes: usize,
    current_field_bytes: usize,
}

impl MultipartStreamParser {
    /// Create a parser for `boundary` enforcing `limits`.
    ///
    /// # Errors
    ///
    /// Returns [`MultipartParseError::InvalidBoundary`] when `boundary` is empty
    /// or longer than 70 bytes.
    pub fn new(
        boundary: impl Into<String>,
        limits: MultipartLimits,
    ) -> Result<Self, MultipartParseError> {
        let boundary = boundary.into();
        if boundary.is_empty() || boundary.len() > 70 {
            return Err(MultipartParseError::InvalidBoundary(boundary));
        }
        let first_delimiter = format!("--{boundary}").into_bytes();
        let body_delimiter = format!("\r\n--{boundary}").into_bytes();
        Ok(Self {
            first_delimiter,
            body_delimiter,
            limits,
            state: ParserState::Preamble,
            buf: Vec::new(),
            parts_seen: 0,
            total_bytes: 0,
            current_field_bytes: 0,
        })
    }

    /// Extract the boundary from a `Content-Type` header and create a parser.
    ///
    /// # Errors
    ///
    /// Returns [`MultipartParseError::InvalidBoundary`] when no boundary parameter
    /// is present or it is invalid.
    pub fn from_content_type(
        content_type: &str,
        limits: MultipartLimits,
    ) -> Result<Self, MultipartParseError> {
        let boundary = extract_boundary(content_type)
            .ok_or_else(|| MultipartParseError::InvalidBoundary(content_type.to_string()))?;
        Self::new(boundary, limits)
    }

    /// Return the configured [`MultipartLimits`].
    #[must_use]
    pub fn limits(&self) -> MultipartLimits {
        self.limits
    }

    /// Feed the next chunk of stream bytes and return any parsed events.
    ///
    /// # Errors
    ///
    /// Returns [`MultipartParseError`] when a limit is exceeded or framing is malformed.
    pub fn push_chunk(&mut self, chunk: &[u8]) -> Result<Vec<MultipartEvent>, MultipartParseError> {
        self.total_bytes = self.total_bytes.saturating_add(chunk.len());
        if self.total_bytes > self.limits.max_total_bytes {
            return Err(MultipartParseError::MaxTotalBytesExceeded {
                max: self.limits.max_total_bytes,
            });
        }
        if self.state == ParserState::Done {
            return Ok(Vec::new());
        }

        self.buf.extend_from_slice(chunk);
        let mut events = Vec::new();

        loop {
            match self.state {
                ParserState::Preamble => {
                    if let Some(pos) = find_subsequence(&self.buf, &self.first_delimiter) {
                        let drain_end = pos + self.first_delimiter.len();
                        self.buf.drain(..drain_end);
                        self.state = ParserState::AfterBoundary;
                    } else {
                        // Keep only enough tail bytes to match a split first delimiter.
                        let keep = self.first_delimiter.len().saturating_sub(1);
                        if self.buf.len() > keep {
                            let drop_len = self.buf.len() - keep;
                            self.buf.drain(..drop_len);
                        }
                        break;
                    }
                }
                ParserState::AfterBoundary => {
                    if self.buf.len() < 2 {
                        break;
                    }
                    if &self.buf[..2] == b"--" {
                        self.buf.drain(..2);
                        self.state = ParserState::Done;
                        break;
                    }
                    if &self.buf[..2] == b"\r\n" {
                        self.buf.drain(..2);
                        self.parts_seen += 1;
                        if self.parts_seen > self.limits.max_parts {
                            return Err(MultipartParseError::MaxPartsExceeded {
                                max: self.limits.max_parts,
                            });
                        }
                        self.current_field_bytes = 0;
                        self.state = ParserState::Headers;
                    } else {
                        return Err(MultipartParseError::MalformedHeader(
                            "expected CRLF or '--' after boundary".to_string(),
                        ));
                    }
                }
                ParserState::Headers => {
                    if let Some(end_pos) = find_subsequence(&self.buf, b"\r\n\r\n") {
                        if end_pos > self.limits.max_part_headers_bytes {
                            return Err(MultipartParseError::MaxPartHeadersBytesExceeded {
                                max: self.limits.max_part_headers_bytes,
                            });
                        }
                        let header_bytes: Vec<u8> = self.buf.drain(..end_pos).collect();
                        self.buf.drain(..4); // consume \r\n\r\n
                        let parsed = parse_part_headers(&header_bytes)?;
                        events.push(MultipartEvent::PartStart(parsed));
                        self.state = ParserState::Body;
                    } else {
                        if self.buf.len() > self.limits.max_part_headers_bytes {
                            return Err(MultipartParseError::MaxPartHeadersBytesExceeded {
                                max: self.limits.max_part_headers_bytes,
                            });
                        }
                        break;
                    }
                }
                ParserState::Body => {
                    if let Some(pos) = find_subsequence(&self.buf, &self.body_delimiter) {
                        if pos > 0 {
                            self.record_field_bytes(pos)?;
                            let data: Vec<u8> = self.buf.drain(..pos).collect();
                            events.push(MultipartEvent::PartChunk(data));
                        }
                        self.buf.drain(..self.body_delimiter.len());
                        events.push(MultipartEvent::PartEnd);
                        self.state = ParserState::AfterBoundary;
                    } else {
                        // Emit safe prefix immediately; retain only delimiter.len() - 1 lookahead bytes.
                        let keep = self.body_delimiter.len().saturating_sub(1);
                        if self.buf.len() > keep {
                            let emit_len = self.buf.len() - keep;
                            self.record_field_bytes(emit_len)?;
                            let data: Vec<u8> = self.buf.drain(..emit_len).collect();
                            events.push(MultipartEvent::PartChunk(data));
                        }
                        break;
                    }
                }
                ParserState::Done => break,
            }
        }

        Ok(events)
    }

    /// Signal end of stream and verify that the closing boundary was observed.
    ///
    /// # Errors
    ///
    /// Returns [`MultipartParseError::UnexpectedEof`] when the stream ended
    /// before `--<boundary>--`.
    pub fn finish(&mut self) -> Result<Vec<MultipartEvent>, MultipartParseError> {
        if self.state != ParserState::Done {
            return Err(MultipartParseError::UnexpectedEof);
        }
        Ok(Vec::new())
    }

    fn record_field_bytes(&mut self, len: usize) -> Result<(), MultipartParseError> {
        self.current_field_bytes = self.current_field_bytes.saturating_add(len);
        if self.current_field_bytes > self.limits.max_field_bytes {
            return Err(MultipartParseError::MaxFieldBytesExceeded {
                max: self.limits.max_field_bytes,
            });
        }
        Ok(())
    }
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let first = needle[0];
    let mut offset = 0;
    while offset <= haystack.len() - needle.len() {
        if let Some(rel) = memchr::memchr(first, &haystack[offset..]) {
            let idx = offset + rel;
            if idx + needle.len() <= haystack.len() && &haystack[idx..idx + needle.len()] == needle
            {
                return Some(idx);
            }
            offset = idx + 1;
        } else {
            return None;
        }
    }
    None
}

fn extract_boundary(content_type: &str) -> Option<String> {
    for part in content_type.split(';').skip(1) {
        let trimmed = part.trim();
        if let Some((key, value)) = trimmed.split_once('=') {
            if key.trim().eq_ignore_ascii_case("boundary") {
                let unquoted = value.trim().trim_matches('"');
                if !unquoted.is_empty() {
                    return Some(unquoted.to_string());
                }
            }
        }
    }
    None
}

fn parse_part_headers(raw: &[u8]) -> Result<MultipartPartHeader, MultipartParseError> {
    let text = std::str::from_utf8(raw)
        .map_err(|err| MultipartParseError::MalformedHeader(err.to_string()))?;

    let mut headers = Vec::new();
    let mut name: Option<String> = None;
    let mut filename: Option<String> = None;
    let mut content_type: Option<String> = None;

    for line in text.split("\r\n") {
        if line.is_empty() {
            continue;
        }
        let (key, value) = line.split_once(':').ok_or_else(|| {
            MultipartParseError::MalformedHeader(format!("missing colon in header: {line}"))
        })?;
        let key_trimmed = key.trim();
        let val_trimmed = value.trim();
        headers.push((key_trimmed.to_string(), val_trimmed.to_string()));

        if key_trimmed.eq_ignore_ascii_case("content-disposition") {
            for param in val_trimmed.split(';').skip(1) {
                let param = param.trim();
                if let Some((pkey, pval)) = param.split_once('=') {
                    let pkey = pkey.trim();
                    let pval = pval.trim().trim_matches('"');
                    if pkey.eq_ignore_ascii_case("name") {
                        name = Some(pval.to_string());
                    } else if pkey.eq_ignore_ascii_case("filename") {
                        filename = Some(pval.to_string());
                    }
                }
            }
        } else if key_trimmed.eq_ignore_ascii_case("content-type") {
            content_type = Some(val_trimmed.to_string());
        }
    }

    let name = name.ok_or(MultipartParseError::MissingContentDisposition)?;
    Ok(MultipartPartHeader {
        name,
        filename,
        content_type,
        headers,
    })
}
