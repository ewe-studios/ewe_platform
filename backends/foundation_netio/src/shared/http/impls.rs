#![allow(clippy::type_complexity)]

use crate::netcap::ConnectionContext;
use crate::shared::client::body_reader::{is_would_block, AsyncSendSafeBody, ReadWakeSource};
use crate::shared::client::CompressionConfig;
use crate::shared::client::StringBodyError;
use crate::shared::http::errors::{
    ChunkStateError, Http11RenderError, HttpReaderError, LineFeedError, Result, SimpleHttpError,
    SimpleHttpResult, SimpleRequestError, StringHandlingError,
};
use crate::shared::http::{ContentLengthEnforcingIterator, Extensions as ClientExtensions};
use derive_more::From;
use foundation_core::extensions::result_ext::{BoxedError, SendableBoxedError};
use foundation_core::extensions::strings_ext::{TryIntoString, TryIntoStringError};
use foundation_core::io::ioutils::{self, ByteBufferPointer, SharedByteBufferStream};
use foundation_core::io::readers::EOFStreamReader;
use foundation_core::io::readers::LimitedBatchStreamReader;
use foundation_core::io::readers::LimitedEOFStreamReader;
use foundation_core::io::readers::{BatchReader, Data, DataBytesError, DataBytesUntilBlock};
use foundation_core::io::ubytes;
use foundation_core::url::Uri;
use foundation_core::valtron::{
    BoxedResultIterator, BoxedSendableDataIterator, BoxedSendableIterator, CloneableFn,
    StringBoxedIterator, TransformIterator, VecBoxedIterator,
};
use regex::{self, Regex};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::Cursor;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::{
    collections::BTreeMap, convert::Infallible, io::Read, str::FromStr, string::FromUtf8Error,
};

pub type Trailer = String;
pub type Extensions = Vec<(String, Option<String>)>;

#[derive(Clone, Debug, PartialEq, PartialOrd, Eq, Ord)]
pub enum ChunkedData {
    Data(Vec<u8>, Option<Extensions>),
    Trailers(Vec<(String, Option<String>)>),
    DataEnded,
}

impl ChunkedData {
    /// Convert chunked data to bytes for transmission.
    ///
    /// # Panics
    /// Panics if extension value cloning fails.
    pub fn into_bytes(&mut self) -> Vec<u8> {
        match self {
            Self::Data(data, exts) => {
                let hexa_octet = format!("{:x}", data.len());
                let extension_string: Option<Vec<String>> = exts.as_mut().map(|extensions| {
                    extensions
                        .iter_mut()
                        .map(|(key, value)| {
                            if value.is_none() {
                                format!("; {key}")
                            } else {
                                let cloned_value = value.clone().unwrap();
                                format!("; {key}=\"{cloned_value}\"")
                            }
                        })
                        .collect()
                });

                let mut chunk_data: Vec<u8> = Vec::new();
                if let Some(ext_str) = extension_string {
                    chunk_data
                        .append(&mut format!("{} {}", hexa_octet, ext_str.join("")).into_bytes());
                } else {
                    chunk_data.extend(hexa_octet.into_bytes());
                }

                chunk_data.append(data);
                chunk_data
            }
            Self::DataEnded => b"0\r\n".to_vec(),
            Self::Trailers(trailers) => {
                let content: Vec<String> = trailers
                    .iter()
                    .map(|(key, value)| {
                        if value.is_some() {
                            let v = value.clone().unwrap();
                            format!("{key}:{v}")
                        } else {
                            key.clone()
                        }
                    })
                    .collect();
                content.join(";").into_bytes()
            }
        }
    }
}

pub type ChunkedVecIterator<E> = BoxedResultIterator<ChunkedData, E>;
pub type LineFeedVecIterator<E> = BoxedResultIterator<LineFeed, E>;

/// Caps the total number of chunk payload bytes a chunked body may yield.
///
/// Every item from `parent` is passed through while the running total of
/// [`ChunkedData::Data`] payload bytes stays `<= limit`. The item that would
/// take the total past `limit` is not yielded; instead the iterator yields
/// [`HttpReaderError::LimitReached`] once and is finished from then on.
///
/// [`ChunkedData::DataEnded`] and [`ChunkedData::Trailers`] carry no body
/// payload and do not count toward the limit (trailer size is the chunk
/// parser's concern).
///
/// Errors from `parent` are propagated unchanged, after which the iterator is
/// finished: a chunked stream cannot be resynchronised after a framing error.
/// Once `parent` returns `None` it is never polled again.
pub struct ChunkedDataLimitIterator {
    limit: BodySizeLimit,
    parent: ChunkedVecIterator<BoxedError>,
    collected: usize,
    finished: bool,
}

impl ChunkedDataLimitIterator {
    #[must_use]
    pub fn new(limit: BodySizeLimit, parent: ChunkedVecIterator<BoxedError>) -> Self {
        Self {
            limit,
            parent,
            collected: 0,
            finished: false,
        }
    }
}

impl Iterator for ChunkedDataLimitIterator {
    type Item = Result<ChunkedData, BoxedError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        let Some(item) = self.parent.next() else {
            self.finished = true;
            return None;
        };

        let data = match item {
            Ok(data) => data,
            Err(err) => {
                self.finished = true;
                return Some(Err(err));
            }
        };

        if let ChunkedData::Data(content, _) = &data {
            match self.collected.checked_add(content.len()) {
                Some(total) if total <= self.limit => self.collected = total,
                _ => {
                    self.finished = true;
                    return Some(Err(Box::new(HttpReaderError::LimitReached(self.limit))));
                }
            }
        }

        Some(Ok(data))
    }
}

pub type BodySize = u64;
pub type BodySizeLimit = usize;

#[derive(Clone, Debug)]
pub enum Body {
    /// [`Self::FullBody`] let indicates when you wish to read the full
    /// content of the stream till EOF, if the second option is supplied
    /// then its used to limit the total read amount.
    FullBody(SimpleHeaders, Option<BodySizeLimit>),

    /// `LimitedBody` returns a body which is limited by the size and will
    /// attempt to read that exact size via `Reader::read_exact`.
    LimitedBody(BodySize, SimpleHeaders),

    /// `ChunkedBody` returns a chunked body for iterating through
    /// a chunked encoded body of data think transfer encoding style data.
    ChunkedBody(Vec<String>, SimpleHeaders),

    /// `LineFeedBody` returns a body reader that iterating through
    /// each line yielding each line to the reader.
    LineFeedBody(SimpleHeaders),

    /// `SseBody` indicates an SSE (Server-Sent Events) body that should be
    /// parsed as SSE events after HTTP headers have been processed.
    /// The body content type is `text/event-stream`.
    SseBody(SimpleHeaders),
}

pub enum SimpleBody {
    None,
    Text(String),
    Bytes(Vec<u8>),
    Stream(Option<VecBoxedIterator<BoxedError>>),
    ChunkedStream(Option<ChunkedVecIterator<BoxedError>>),
    LineFeedStream(Option<LineFeedVecIterator<BoxedError>>),
}

impl From<SendSafeBody> for IncomingResponseParts {
    fn from(val: SendSafeBody) -> Self {
        match &val {
            SendSafeBody::None => Self::NoBody,
            SendSafeBody::Text(_) | SendSafeBody::Bytes(_) => Self::SizedBody(val),
            SendSafeBody::Stream(_)
            | SendSafeBody::LineFeedStream(_)
            | SendSafeBody::ChunkedStream(_)
            | SendSafeBody::SseStream(_) => Self::StreamedBody(val),
        }
    }
}

impl From<SendSafeBody> for IncomingRequestParts {
    fn from(val: SendSafeBody) -> Self {
        match &val {
            SendSafeBody::None => Self::NoBody,
            SendSafeBody::Text(_) | SendSafeBody::Bytes(_) => Self::SizedBody(val),
            SendSafeBody::Stream(_)
            | SendSafeBody::LineFeedStream(_)
            | SendSafeBody::ChunkedStream(_)
            | SendSafeBody::SseStream(_) => Self::StreamedBody(val),
        }
    }
}

impl Eq for SimpleBody {}

// PartialEq is implemented but threads the `Self::Stream` and `Self::ChunkedStream`
// differently in that we do not compare the contents but rather compare that both have
// value of same type (i.e both have provided iterators).
#[allow(clippy::match_like_matches_macro)]
impl PartialEq for SimpleBody {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::Text(me), Self::Text(other)) => me == other,
            (Self::Bytes(me), Self::Bytes(other)) => me == other,
            (Self::Stream(me), Self::Stream(other)) => match (me, other) {
                (Some(_this), Some(_that)) => true,
                _ => false,
            },
            (Self::ChunkedStream(me), Self::ChunkedStream(other)) => match (me, other) {
                (Some(_this), Some(_that)) => true,
                _ => false,
            },
            (Self::LineFeedStream(me), Self::LineFeedStream(other)) => match (me, other) {
                (Some(_this), Some(_that)) => true,
                _ => false,
            },
            _ => false,
        }
    }
}

impl core::fmt::Debug for SimpleBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[allow(dead_code)]
        #[derive(Debug)]
        enum SimpleBodyRepr<'a> {
            None,
            Text(&'a str),
            Bytes(&'a [u8]),
            Stream(Option<()>),
            ChunkedStream(Option<()>),
            LineFeedStream(Option<()>),
        }

        let repr = match self {
            Self::None => SimpleBodyRepr::None,
            Self::Text(inner) => SimpleBodyRepr::Text(inner),
            Self::Bytes(inner) => SimpleBodyRepr::Bytes(inner),
            Self::LineFeedStream(inner) => SimpleBodyRepr::LineFeedStream(match inner {
                Some(_) => Some(()),
                None => None,
            }),
            Self::Stream(inner) => SimpleBodyRepr::Stream(match inner {
                Some(_) => Some(()),
                None => None,
            }),
            Self::ChunkedStream(inner) => SimpleBodyRepr::ChunkedStream(match inner {
                Some(_) => Some(()),
                None => None,
            }),
        };

        repr.fmt(f)
    }
}

impl core::fmt::Display for SimpleBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Text(inner) => write!(f, "Text({inner})"),
            Self::Bytes(inner) => write!(f, "Bytes({inner:?})"),
            Self::LineFeedStream(inner) => match inner {
                Some(_) => write!(f, "LineFeedStream(CloneableIterator<T>)"),
                None => write!(f, "LineFeedStream(None)"),
            },
            Self::Stream(inner) => match inner {
                Some(_) => write!(f, "Stream(CloneableIterator<T>)"),
                None => write!(f, "Stream(None)"),
            },
            Self::ChunkedStream(inner) => match inner {
                Some(_) => write!(f, "ChunkedStream(CloneableIterator<T>)"),
                None => write!(f, "ChunkedStream(None)"),
            },
        }
    }
}

/// A readiness signal that stays `Send + Sync` in every feature set.
///
/// `EventReadinessPtr` (in `foundation_core`) drops its `Send`/`Sync` bounds
/// when the `multi` feature is off, which would make `SendSafeBody` and
/// `SimpleIncomingRequest` non-Send. This alias pins the Send bound so the
/// pushable request body's pipe readiness can travel with the request without
/// breaking Send-safety.
pub type BodyReadiness = Arc<dyn foundation_core::valtron::EventReadiness + Send + Sync>;

/// Send-safe body type for requests and other Send contexts.
///
/// Unlike `SimpleBody` which supports non-Send iterator variants for responses,
/// `SendSafeBody` only supports Send-safe variants and can be safely sent across threads.
///
/// Uses `BoxedSendableIterator` (which is Send) instead of `BoxedResultIterator` (which is not).
pub enum SendSafeBody {
    None,
    Text(String),
    Bytes(Vec<u8>),
    // Send-safe iterator variants using BoxedSendableIterator which requires Send
    Stream(Option<BoxedSendableDataIterator<BoxedError>>),
    ChunkedStream(Option<BoxedSendableIterator<ChunkedData, BoxedError>>),
    LineFeedStream(Option<BoxedSendableIterator<LineFeed, BoxedError>>),
    /// SSE event stream body.
    ///
    /// WHY: SSE responses have `Content-Type: text/event-stream` and need special handling.
    /// WHAT: Holds an iterator that yields SSE events (`ParseResult`) parsed from the stream.
    ///
    /// NOTE: The iterator wraps an `SseParser` that reads lines and yields parsed SSE events.
    /// This allows the HTTP layer to return a complete SSE body handler to the caller.
    SseStream(Option<BoxedSendableIterator<crate::event_source::ParseResult, SendableBoxedError>>),
}

// `TryClone`/`TryCloneError` live in foundation_core so any crate can implement
// the capability without depending on the HTTP layer. Re-exported below so
// `foundation_netio::shared::http::TryClone` keeps resolving for callers who
// reach for it alongside `SendSafeBody`.
pub use foundation_core::traits::{TryClone, TryCloneError};

impl TryClone for SendSafeBody {
    type Error = TryCloneError;

    /// Clone a replayable body.
    ///
    /// `None`/`Text`/`Bytes` are owned data and copy freely. The iterator
    /// variants wrap a source that is consumed as it is read: duplicating one
    /// would hand out two handles to the same exhausted stream, so they are
    /// refused rather than quietly yielding an empty body.
    ///
    /// This is what lets an SSE reconnect resend its JSON payload — a POST
    /// replayed without its body is rejected by the server with 400.
    fn try_clone(&self) -> std::result::Result<Self, Self::Error> {
        match self {
            Self::None => Ok(Self::None),
            Self::Text(text) => Ok(Self::Text(text.clone())),
            Self::Bytes(bytes) => Ok(Self::Bytes(bytes.clone())),
            Self::Stream(_) => Err(TryCloneError::NotReplayable("SendSafeBody::Stream")),
            Self::ChunkedStream(_) => {
                Err(TryCloneError::NotReplayable("SendSafeBody::ChunkedStream"))
            }
            Self::LineFeedStream(_) => {
                Err(TryCloneError::NotReplayable("SendSafeBody::LineFeedStream"))
            }
            Self::SseStream(_) => Err(TryCloneError::NotReplayable("SendSafeBody::SseStream")),
        }
    }
}

impl Eq for SendSafeBody {}

// PartialEq implementation matching SimpleBody's logic
#[allow(clippy::match_like_matches_macro)]
impl PartialEq for SendSafeBody {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::Text(me), Self::Text(other)) => me == other,
            (Self::Bytes(me), Self::Bytes(other)) => me == other,
            (Self::Stream(me), Self::Stream(other)) => match (me, other) {
                (Some(_), Some(_)) => true,
                (None, None) => true,
                _ => false,
            },
            (Self::ChunkedStream(me), Self::ChunkedStream(other)) => match (me, other) {
                (Some(_), Some(_)) => true,
                (None, None) => true,
                _ => false,
            },
            (Self::LineFeedStream(me), Self::LineFeedStream(other)) => match (me, other) {
                (Some(_), Some(_)) => true,
                (None, None) => true,
                _ => false,
            },
            (Self::SseStream(me), Self::SseStream(other)) => match (me, other) {
                (Some(_), Some(_)) => true,
                (None, None) => true,
                _ => false,
            },
            _ => false,
        }
    }
}

// Debug implementation matching SimpleBody's logic
impl core::fmt::Debug for SendSafeBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[allow(dead_code)]
        #[derive(Debug)]
        enum SendSafeBodyRepr<'a> {
            None,
            Text(&'a str),
            Bytes(&'a [u8]),
            Stream(Option<()>),
            ChunkedStream(Option<()>),
            LineFeedStream(Option<()>),
            SseStream(Option<()>),
        }

        let repr = match self {
            Self::None => SendSafeBodyRepr::None,
            Self::Text(s) => SendSafeBodyRepr::Text(s),
            Self::Bytes(b) => SendSafeBodyRepr::Bytes(b),
            Self::Stream(Some(_)) => SendSafeBodyRepr::Stream(Some(())),
            Self::Stream(None) => SendSafeBodyRepr::Stream(None),
            Self::ChunkedStream(Some(_)) => SendSafeBodyRepr::ChunkedStream(Some(())),
            Self::ChunkedStream(None) => SendSafeBodyRepr::ChunkedStream(None),
            Self::LineFeedStream(Some(_)) => SendSafeBodyRepr::LineFeedStream(Some(())),
            Self::LineFeedStream(None) => SendSafeBodyRepr::LineFeedStream(None),
            Self::SseStream(Some(_)) => SendSafeBodyRepr::SseStream(Some(())),
            Self::SseStream(None) => SendSafeBodyRepr::SseStream(None),
        };

        write!(f, "{repr:?}")
    }
}

// Conversion from SendSafeBody -> SimpleBody (for rendering)
// BoxedSendableIterator (Box<dyn Iterator + Send>) can coerce to
// BoxedResultIterator (Box<dyn Iterator>) by forgetting the Send bound.
impl From<SendSafeBody> for SimpleBody {
    fn from(value: SendSafeBody) -> Self {
        match value {
            SendSafeBody::Text(s) => Self::Text(s),
            SendSafeBody::Bytes(b) => Self::Bytes(b),
            SendSafeBody::Stream(iter) => {
                let bytes_iter = iter.map(|i| {
                    // Report a retry at once instead of looping in one poll
                    // (issue #1375).
                    let wrapped = DataBytesUntilBlock::new(i).map(|chunk| {
                        chunk.map_err(|error| -> BoxedError {
                            match error {
                                DataBytesError::WouldBlock => Box::new(StringBodyError::WouldBlock),
                                DataBytesError::Source(error) => error,
                            }
                        })
                    });
                    Box::new(wrapped) as VecBoxedIterator<BoxedError>
                });
                Self::Stream(bytes_iter)
            }
            // Cast Box<dyn Iterator + Send> to Box<dyn Iterator> by forgetting Send bound
            SendSafeBody::ChunkedStream(iter) => {
                Self::ChunkedStream(iter.map(|i| i as ChunkedVecIterator<BoxedError>))
            }
            SendSafeBody::LineFeedStream(iter) => {
                Self::LineFeedStream(iter.map(|i| i as LineFeedVecIterator<BoxedError>))
            }
            // SseStream cannot be converted to SimpleBody as it requires special handling.
            // In this case, we return SimpleBody::None as SSE streams should be handled separately.
            SendSafeBody::None | SendSafeBody::SseStream(_) => Self::None,
        }
    }
}

impl SendSafeBody {
    /// Consume this body and return an async stream yielding byte chunks.
    ///
    /// - `Text` / `Bytes` → yields one chunk then ends.
    /// - `Stream` / `ChunkedStream` / `LineFeedStream` / `SseStream` → yields each chunk from the inner iterator.
    /// - `None` → yields nothing.
    #[allow(clippy::wrong_self_convention)]
    #[must_use]
    pub fn to_async(self) -> AsyncSendSafeBody {
        AsyncSendSafeBody::from(self)
    }
}

/// `RenderHttp` lets types implement the ability to be rendered into
/// http protocol which makes it easily for more structured types.
#[allow(unused)]
pub trait RenderHttp {
    type Error: From<FromUtf8Error> + From<BoxedError> + From<std::io::Error> + 'static;

    /// Render HTTP message to an iterator of byte vectors.
    ///
    /// # Errors
    /// Returns `Self::Error` if rendering fails.
    fn http_render(
        self,
    ) -> std::result::Result<BoxedResultIterator<Vec<u8>, Self::Error>, Self::Error>
    where
        Self: Sized;

    /// Render HTTP message to a writer.
    ///
    /// # Errors
    /// Returns `Self::Error` if writing fails.
    fn http_render_to_writer<W>(self, writer: &mut W) -> std::result::Result<usize, Self::Error>
    where
        W: std::io::Write,
        Self: Sized,
    {
        let render_bytes = self.http_render()?;

        let mut total_bytes = 0;
        for next_bytes in render_bytes {
            let bytes = next_bytes?;
            writer.write_all(&bytes)?;
            total_bytes += bytes.len();
        }

        writer.flush()?;

        Ok(total_bytes)
    }

    /// Render HTTP message with encoded bytes to a writer.
    ///
    /// # Errors
    /// Returns `Self::Error` if writing or encoding fails.
    fn http_render_encoded_to_writer<E, W>(
        self,
        writer: &mut W,
        encoder: E,
    ) -> std::result::Result<usize, Self::Error>
    where
        W: std::io::Write,
        E: Fn(Result<Vec<u8>, Self::Error>) -> Option<Result<Vec<u8>, Self::Error>>
            + Send
            + 'static,
        Self: Sized,
    {
        let render_bytes = self.http_render()?;
        let transformed = TransformIterator::new(Box::new(encoder), render_bytes);

        let mut total_bytes = 0;
        for next_bytes in transformed {
            let bytes = next_bytes?;
            writer.write_all(&bytes)?;
            total_bytes += bytes.len();
        }

        writer.flush()?;
        Ok(total_bytes)
    }

    /// Render HTTP message as encoded strings.
    ///
    /// # Errors
    /// Returns `Self::Error` if encoding fails.
    fn http_render_encoded_string<E>(
        self,
        encoder: E,
    ) -> std::result::Result<StringBoxedIterator<Self::Error>, Self::Error>
    where
        E: Fn(Result<Vec<u8>, Self::Error>) -> Option<Result<String, Self::Error>> + Send + 'static,
        Self: Sized,
    {
        let render_bytes = self.http_render()?;
        let transformed = TransformIterator::new(Box::new(encoder), render_bytes);
        Ok(Box::new(transformed))
    }

    /// Render HTTP message as UTF-8 strings.
    ///
    /// # Errors
    /// Returns `Self::Error` if UTF-8 decoding fails.
    fn http_render_utf8_string(
        self,
    ) -> std::result::Result<StringBoxedIterator<Self::Error>, Self::Error>
    where
        Self: Sized,
    {
        self.http_render_encoded_string(|part_result| match part_result {
            Ok(part) => match String::from_utf8(part) {
                Ok(inner) => Some(Ok(inner)),
                Err(err) => Some(Err(err.into())),
            },
            Err(err) => Some(Err(err)),
        })
    }

    /// Render HTTP message as a single string.
    ///
    /// # Errors
    /// Returns `Self::Error` if rendering fails.
    fn http_render_string(self) -> std::result::Result<String, Self::Error>
    where
        Self: Sized,
    {
        let mut encoded_content = String::new();
        for part in self.http_render_utf8_string()? {
            let inner = part?;
            encoded_content.push_str(&inner);
        }
        Ok(encoded_content)
    }
}

// -- HTTP Artefacts

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Proto {
    HTTP10,
    HTTP11,
    HTTP20,
    HTTP30,
    Custom(String),
}

impl From<String> for Proto {
    fn from(value: String) -> Self {
        Self::from_str(&value).expect("should match protocols")
    }
}

impl From<&str> for Proto {
    fn from(value: &str) -> Self {
        Self::from_str(value).expect("should match protocols")
    }
}

impl FromStr for Proto {
    type Err = StringHandlingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let upper = s.to_uppercase();
        match upper.as_str() {
            "HTTP/1.0" | "HTTP 1.0" | "HTTP10" | "HTTP_10" => Ok(Self::HTTP10),
            "HTTP/1.1" | "HTTP 1.1" | "HTTP11" | "HTTP_11" => Ok(Self::HTTP11),
            "HTTP/2.0" | "HTTP 2.0" | "HTTP20" | "HTTP_20" => Ok(Self::HTTP20),
            "HTTP/3.0" | "HTTP 3.0" | "HTTP30" | "HTTP_30" => Ok(Self::HTTP30),
            _ => Ok(Self::Custom(upper)),
        }
    }
}

impl core::fmt::Display for Proto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HTTP10 => write!(f, "HTTP/1.0"),
            Self::HTTP11 => write!(f, "HTTP/1.1"),
            Self::HTTP20 => write!(f, "HTTP/2.0"),
            Self::HTTP30 => write!(f, "HTTP/3.0"),
            Self::Custom(inner) => write!(f, "{inner:?}"),
        }
    }
}

pub type SimpleHeaders = BTreeMap<SimpleHeader, Vec<String>>;

/// Splits a header value at separators outside HTTP quoted strings.
pub fn split_header_values(input: &str, separator: char) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    let mut escaped = false;
    input.split(move |character| {
        if escaped {
            escaped = false;
        } else if quoted && character == '\\' {
            escaped = true;
        } else if character == '"' {
            quoted = !quoted;
        } else {
            return !quoted && character == separator;
        }
        false
    })
}

fn split_header_list<'a>(key: &SimpleHeader, value: &'a str) -> impl Iterator<Item = String> + 'a {
    let quoted = *key == SimpleHeader::ACCEPT;
    let mut raw = value.split(',');
    let mut list = split_header_values(value, ',');
    std::iter::from_fn(move || {
        let part = if quoted { list.next() } else { raw.next() };
        part.map(|part| part.trim().to_owned())
    })
}

/// A logging-safe view of [`SimpleHeaders`] with sensitive values redacted.
///
/// WHY: request/response header logging previously wrote every header value
/// with `{:?}`, so a `Bearer <token>` in `Authorization` (`HuggingFace`, `OpenAI`,
/// Anthropic, …) — or a `Cookie` / `X-Api-Key` — landed in plaintext wherever
/// that tracing was enabled. Credentials must never reach logs. `Debug` on this
/// wrapper renders the same map but replaces the values of sensitive headers
/// with `[REDACTED]`, so callers just wrap: `tracing::info!("… {:?}",
/// RedactedHeaders(&headers))`.
pub struct RedactedHeaders<'a>(pub &'a SimpleHeaders);

impl SimpleHeader {
    /// Whether this header's value carries a credential and must be redacted in
    /// logs. Custom headers are matched case-insensitively on common names.
    #[must_use]
    pub fn is_sensitive(&self) -> bool {
        match self {
            SimpleHeader::AUTHORIZATION
            | SimpleHeader::PROXY_AUTHORIZATION
            | SimpleHeader::COOKIE
            | SimpleHeader::SET_COOKIE => true,
            SimpleHeader::Custom(name) => {
                let n = name.to_ascii_lowercase();
                n == "x-api-key"
                    || n == "api-key"
                    || n == "x-auth-token"
                    || n == "x-amz-security-token"
                    || n.contains("secret")
                    || n.contains("token")
                    || n.contains("password")
            }
            _ => false,
        }
    }
}

impl core::fmt::Debug for RedactedHeaders<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut map = f.debug_map();
        for (header, values) in self.0 {
            if header.is_sensitive() {
                map.entry(header, &"[REDACTED]");
            } else {
                map.entry(header, values);
            }
        }
        map.finish()
    }
}

/// `is_sub_set_of_other_header` returns True if the `SimpleHeaders` is a subset of the
/// other headers in `other`.
#[must_use]
pub fn is_sub_set_of_other_header(this: &SimpleHeaders, other: &SimpleHeaders) -> bool {
    for (key, value) in this {
        match other.get(key) {
            Some(other_value) => {
                if value == other_value {
                    continue;
                }
                return false;
            }
            None => return false,
        }
    }
    true
}

/// HTTP Headers
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SimpleHeader {
    ACCEPT,
    ACCEPT_CHARSET,
    ACCEPT_ENCODING,
    ACCEPT_LANGUAGE,
    ACCEPT_RANGES,
    ACCESS_CONTROL_ALLOW_CREDENTIALS,
    ACCESS_CONTROL_ALLOW_HEADERS,
    ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN,
    ACCESS_CONTROL_EXPOSE_HEADERS,
    ACCESS_CONTROL_MAX_AGE,
    ACCESS_CONTROL_REQUEST_HEADERS,
    ACCESS_CONTROL_REQUEST_METHOD,
    AGE,
    ALLOW,
    ALT_SVC,
    AUTHORIZATION,
    CACHE_CONTROL,
    CACHE_STATUS,
    CDN_CACHE_CONTROL,
    CONNECTION,
    CONTENT_DISPOSITION,
    CONTENT_ENCODING,
    CONTENT_LANGUAGE,
    CONTENT_LENGTH,
    CONTENT_LOCATION,
    CONTENT_RANGE,
    CONTENT_SECURITY_POLICY,
    CONTENT_SECURITY_POLICY_REPORT_ONLY,
    CONTENT_TYPE,
    COOKIE,
    DNT,
    DATE,
    ETAG,
    EXPECT,
    EXPIRES,
    FORWARDED,
    FROM,
    HOST,
    IF_MATCH,
    IF_MODIFIED_SINCE,
    IF_NONE_MATCH,
    IF_RANGE,
    IF_UNMODIFIED_SINCE,
    LAST_MODIFIED,
    KEEP_ALIVE,
    LINK,
    LOCATION,
    MAX_FORWARDS,
    ORIGIN,
    PRAGMA,
    PROXY_AUTHENTICATE,
    PROXY_AUTHORIZATION,
    PUBLIC_KEY_PINS,
    PUBLIC_KEY_PINS_REPORT_ONLY,
    RANGE,
    REFERER,
    REFERRER_POLICY,
    REFRESH,
    RETRY_AFTER,
    SEC_WEBSOCKET_ACCEPT,
    SEC_WEBSOCKET_EXTENSIONS,
    SEC_WEBSOCKET_KEY,
    SEC_WEBSOCKET_PROTOCOL,
    SEC_WEBSOCKET_VERSION,
    SERVER,
    SET_COOKIE,
    STRICT_TRANSPORT_SECURITY,
    TE,
    TRAILER,
    TRANSFER_ENCODING,
    UPGRADE,
    UPGRADE_INSECURE_REQUESTS,
    USER_AGENT,
    VARY,
    VIA,
    WARNING,
    WWW_AUTHENTICATE,
    X_CONTENT_TYPE_OPTIONS,
    X_DNS_PREFETCH_CONTROL,
    X_FRAME_OPTIONS,
    X_XSS_PROTECTION,

    // gRPC / Connect protocol headers (Decision 12 §4) — first-class lowercase
    // variants so the RPC layer never hand-writes these as `Custom`.
    GRPC_STATUS,
    GRPC_MESSAGE,
    GRPC_ENCODING,
    GRPC_ACCEPT_ENCODING,
    GRPC_TIMEOUT,
    GRPC_STATUS_DETAILS_BIN,
    CONNECT_PROTOCOL_VERSION,
    CONNECT_TIMEOUT_MS,
    CONNECT_CONTENT_ENCODING,
    CONNECT_ACCEPT_ENCODING,

    Custom(String),
}

impl SimpleHeader {
    /// A header that has no named variant.
    ///
    /// The name is lowercase, because a header name is case-insensitive and a
    /// JavaScript `Headers` object always gives lowercase names. Two spellings
    /// of one name must compare equal.
    pub fn custom<S: Into<String>>(value: S) -> Self {
        Self::Custom(value.into().to_ascii_lowercase())
    }
}

impl From<String> for SimpleHeader {
    fn from(value: String) -> Self {
        let upper = value.to_uppercase();
        match upper.as_str() {
            "KEEP_ALIVE" | "KEEP-ALIVE" => Self::KEEP_ALIVE,
            "ACCEPT" => Self::ACCEPT,
            "ACCEPT-CHARSET" => Self::ACCEPT_CHARSET,
            "ACCEPT-ENCODING" => Self::ACCEPT_ENCODING,
            "ACCEPT-LANGUAGE" => Self::ACCEPT_LANGUAGE,
            "ACCEPT-RANGES" => Self::ACCEPT_RANGES,
            "ACCESS-CONTROL-ALLOW-CREDENTIALS" => Self::ACCESS_CONTROL_ALLOW_CREDENTIALS,
            "ACCESS-CONTROL-ALLOW-HEADERS" => Self::ACCESS_CONTROL_ALLOW_HEADERS,
            "ACCESS-CONTROL-ALLOW-METHODS" => Self::ACCESS_CONTROL_ALLOW_METHODS,
            "ACCESS-CONTROL-ALLOW-ORIGIN" => Self::ACCESS_CONTROL_ALLOW_ORIGIN,
            "ACCESS-CONTROL-EXPOSE-HEADERS" => Self::ACCESS_CONTROL_EXPOSE_HEADERS,
            "ACCESS-CONTROL-MAX-AGE" => Self::ACCESS_CONTROL_MAX_AGE,
            "ACCESS-CONTROL-REQUEST-HEADERS" => Self::ACCESS_CONTROL_REQUEST_HEADERS,
            "ACCESS-CONTROL-REQUEST-METHOD" => Self::ACCESS_CONTROL_REQUEST_METHOD,
            "AGE" => Self::AGE,
            "ALLOW" => Self::ALLOW,
            "ALT-SVC" => Self::ALT_SVC,
            "AUTHORIZATION" => Self::AUTHORIZATION,
            "CACHE-CONTROL" => Self::CACHE_CONTROL,
            "CACHE-STATUS" => Self::CACHE_STATUS,
            "CDN-CACHE-CONTROL" => Self::CDN_CACHE_CONTROL,
            "CONNECTION" => Self::CONNECTION,
            "CONTENT-DISPOSITION" => Self::CONTENT_DISPOSITION,
            "CONTENT-ENCODING" => Self::CONTENT_ENCODING,
            "CONTENT-LANGUAGE" => Self::CONTENT_LANGUAGE,
            "CONTENT-LENGTH" => Self::CONTENT_LENGTH,
            "CONTENT-LOCATION" => Self::CONTENT_LOCATION,
            "CONTENT-RANGE" => Self::CONTENT_RANGE,
            "CONTENT-SECURITY-POLICY" => Self::CONTENT_SECURITY_POLICY,
            "CONTENT-SECURITY-POLICY-REPORT-ONLY" => Self::CONTENT_SECURITY_POLICY_REPORT_ONLY,
            "CONTENT-TYPE" => Self::CONTENT_TYPE,
            "COOKIE" => Self::COOKIE,
            "DNT" => Self::DNT,
            "DATE" => Self::DATE,
            "ETAG" => Self::ETAG,
            "EXPECT" => Self::EXPECT,
            "EXPIRES" => Self::EXPIRES,
            "FORWARDED" => Self::FORWARDED,
            "FROM" => Self::FROM,
            "HOST" => Self::HOST,
            "IF-MATCH" => Self::IF_MATCH,
            "IF-MODIFIED-SINCE" => Self::IF_MODIFIED_SINCE,
            "IF-NONE-MATCH" => Self::IF_NONE_MATCH,
            "IF-RANGE" => Self::IF_RANGE,
            "IF-UNMODIFIED-SINCE" => Self::IF_UNMODIFIED_SINCE,
            "LAST-MODIFIED" => Self::LAST_MODIFIED,
            "LINK" => Self::LINK,
            "LOCATION" => Self::LOCATION,
            "MAX-FORWARDS" => Self::MAX_FORWARDS,
            "ORIGIN" => Self::ORIGIN,
            "PRAGMA" => Self::PRAGMA,
            "PROXY-AUTHENTICATE" => Self::PROXY_AUTHENTICATE,
            "PROXY-AUTHORIZATION" => Self::PROXY_AUTHORIZATION,
            "PUBLIC-KEY-PINS" => Self::PUBLIC_KEY_PINS,
            "PUBLIC-KEY-PINS-REPORT-ONLY" => Self::PUBLIC_KEY_PINS_REPORT_ONLY,
            "RANGE" => Self::RANGE,
            "REFERER" => Self::REFERER,
            "REFERRER-POLICY" => Self::REFERRER_POLICY,
            "REFRESH" => Self::REFRESH,
            "RETRY-AFTER" => Self::RETRY_AFTER,
            "SEC-WEBSOCKET-ACCEPT" => Self::SEC_WEBSOCKET_ACCEPT,
            "SEC-WEBSOCKET-EXTENSIONS" => Self::SEC_WEBSOCKET_EXTENSIONS,
            "SEC-WEBSOCKET-KEY" => Self::SEC_WEBSOCKET_KEY,
            "SEC-WEBSOCKET-PROTOCOL" => Self::SEC_WEBSOCKET_PROTOCOL,
            "SEC-WEBSOCKET-VERSION" => Self::SEC_WEBSOCKET_VERSION,
            "SERVER" => Self::SERVER,
            "SET-COOKIE" => Self::SET_COOKIE,
            "STRICT-TRANSPORT-SECURITY" => Self::STRICT_TRANSPORT_SECURITY,
            "TE" => Self::TE,
            "TRAILER" => Self::TRAILER,
            "TRANSFER-ENCODING" => Self::TRANSFER_ENCODING,
            "UPGRADE" => Self::UPGRADE,
            "UPGRADE-INSECURE-REQUESTS" => Self::UPGRADE_INSECURE_REQUESTS,
            "USER-AGENT" => Self::USER_AGENT,
            "VARY" => Self::VARY,
            "VIA" => Self::VIA,
            "WARNING" => Self::WARNING,
            "WWW-AUTHENTICATE" => Self::WWW_AUTHENTICATE,
            "X-CONTENT-TYPE-OPTIONS" => Self::X_CONTENT_TYPE_OPTIONS,
            "X-DNS-PREFETCH-CONTROL" => Self::X_DNS_PREFETCH_CONTROL,
            "X-FRAME-OPTIONS" => Self::X_FRAME_OPTIONS,
            "X-XSS-PROTECTION" => Self::X_XSS_PROTECTION,
            // gRPC / Connect protocol headers (case-insensitive inbound match).
            "GRPC-STATUS" => Self::GRPC_STATUS,
            "GRPC-MESSAGE" => Self::GRPC_MESSAGE,
            "GRPC-ENCODING" => Self::GRPC_ENCODING,
            "GRPC-ACCEPT-ENCODING" => Self::GRPC_ACCEPT_ENCODING,
            "GRPC-TIMEOUT" => Self::GRPC_TIMEOUT,
            "GRPC-STATUS-DETAILS-BIN" => Self::GRPC_STATUS_DETAILS_BIN,
            "CONNECT-PROTOCOL-VERSION" => Self::CONNECT_PROTOCOL_VERSION,
            "CONNECT-TIMEOUT-MS" => Self::CONNECT_TIMEOUT_MS,
            "CONNECT-CONTENT-ENCODING" => Self::CONNECT_CONTENT_ENCODING,
            "CONNECT-ACCEPT-ENCODING" => Self::CONNECT_ACCEPT_ENCODING,
            // A header name is case-insensitive; keep one canonical spelling.
            _ => Self::Custom(value.to_ascii_lowercase()),
        }
    }
}

impl FromStr for SimpleHeader {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(String::from(s)))
    }
}

impl core::fmt::Display for SimpleHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // NOTE (Decision 12 §4): known variants render CANONICAL LOWERCASE on
            // the wire (HTTP/2 mandates lowercase; HTTP/1.1 is case-insensitive so
            // this is safe). `Custom` preserves the caller's exact casing.
            Self::Custom(inner) => write!(f, "{inner}"),
            Self::ACCEPT => write!(f, "accept"),
            Self::KEEP_ALIVE => write!(f, "keep-alive"),
            Self::ACCEPT_CHARSET => write!(f, "accept-charset"),
            Self::ACCEPT_ENCODING => write!(f, "accept-encoding"),
            Self::ACCEPT_LANGUAGE => write!(f, "accept-language"),
            Self::ACCEPT_RANGES => write!(f, "accept-ranges"),
            Self::ACCESS_CONTROL_ALLOW_CREDENTIALS => write!(f, "access-control-allow-credentials"),
            Self::ACCESS_CONTROL_ALLOW_HEADERS => write!(f, "access-control-allow-headers"),
            Self::ACCESS_CONTROL_ALLOW_METHODS => write!(f, "access-control-allow-methods"),
            Self::ACCESS_CONTROL_ALLOW_ORIGIN => write!(f, "access-control-allow-origin"),
            Self::ACCESS_CONTROL_EXPOSE_HEADERS => write!(f, "access-control-expose-headers"),
            Self::ACCESS_CONTROL_MAX_AGE => write!(f, "access-control-max-age"),
            Self::ACCESS_CONTROL_REQUEST_HEADERS => write!(f, "access-control-request-headers"),
            Self::ACCESS_CONTROL_REQUEST_METHOD => write!(f, "access-control-request-method"),
            Self::AGE => write!(f, "age"),
            Self::ALLOW => write!(f, "allow"),
            Self::ALT_SVC => write!(f, "alt-svc"),
            Self::AUTHORIZATION => write!(f, "authorization"),
            Self::CACHE_CONTROL => write!(f, "cache-control"),
            Self::CACHE_STATUS => write!(f, "cache-status"),
            Self::CDN_CACHE_CONTROL => write!(f, "cdn-cache-control"),
            Self::CONNECTION => write!(f, "connection"),
            Self::CONTENT_DISPOSITION => write!(f, "content-disposition"),
            Self::CONTENT_ENCODING => write!(f, "content-encoding"),
            Self::CONTENT_LANGUAGE => write!(f, "content-language"),
            Self::CONTENT_LENGTH => write!(f, "content-length"),
            Self::CONTENT_LOCATION => write!(f, "content-location"),
            Self::CONTENT_RANGE => write!(f, "content-range"),
            Self::CONTENT_SECURITY_POLICY => write!(f, "content-security-policy"),
            Self::CONTENT_SECURITY_POLICY_REPORT_ONLY => {
                write!(f, "content-security-policy-report-only")
            }
            Self::CONTENT_TYPE => write!(f, "content-type"),
            Self::COOKIE => write!(f, "cookie"),
            Self::DNT => write!(f, "dnt"),
            Self::DATE => write!(f, "date"),
            Self::ETAG => write!(f, "etag"),
            Self::EXPECT => write!(f, "expect"),
            Self::EXPIRES => write!(f, "expires"),
            Self::FORWARDED => write!(f, "forwarded"),
            Self::FROM => write!(f, "from"),
            Self::HOST => write!(f, "host"),
            Self::IF_MATCH => write!(f, "if-match"),
            Self::IF_MODIFIED_SINCE => write!(f, "if-modified-since"),
            Self::IF_NONE_MATCH => write!(f, "if-none-match"),
            Self::IF_RANGE => write!(f, "if-range"),
            Self::IF_UNMODIFIED_SINCE => write!(f, "if-unmodified-since"),
            Self::LAST_MODIFIED => write!(f, "last-modified"),
            Self::LINK => write!(f, "link"),
            Self::LOCATION => write!(f, "location"),
            Self::MAX_FORWARDS => write!(f, "max-forwards"),
            Self::ORIGIN => write!(f, "origin"),
            Self::PRAGMA => write!(f, "pragma"),
            Self::PROXY_AUTHENTICATE => write!(f, "proxy-authenticate"),
            Self::PROXY_AUTHORIZATION => write!(f, "proxy-authorization"),
            Self::PUBLIC_KEY_PINS => write!(f, "public-key-pins"),
            Self::PUBLIC_KEY_PINS_REPORT_ONLY => write!(f, "public-key-pins-report-only"),
            Self::RANGE => write!(f, "range"),
            Self::REFERER => write!(f, "referer"),
            Self::REFERRER_POLICY => write!(f, "referrer-policy"),
            Self::REFRESH => write!(f, "refresh"),
            Self::RETRY_AFTER => write!(f, "retry-after"),
            Self::SEC_WEBSOCKET_ACCEPT => write!(f, "sec-websocket-accept"),
            Self::SEC_WEBSOCKET_EXTENSIONS => write!(f, "sec-websocket-extensions"),
            Self::SEC_WEBSOCKET_KEY => write!(f, "sec-websocket-key"),
            Self::SEC_WEBSOCKET_PROTOCOL => write!(f, "sec-websocket-protocol"),
            Self::SEC_WEBSOCKET_VERSION => write!(f, "sec-websocket-version"),
            Self::SERVER => write!(f, "server"),
            Self::SET_COOKIE => write!(f, "set-cookie"),
            Self::STRICT_TRANSPORT_SECURITY => write!(f, "strict-transport-security"),
            Self::TE => write!(f, "te"),
            Self::TRAILER => write!(f, "trailer"),
            Self::TRANSFER_ENCODING => write!(f, "transfer-encoding"),
            Self::UPGRADE => write!(f, "upgrade"),
            Self::UPGRADE_INSECURE_REQUESTS => write!(f, "upgrade-insecure-requests"),
            Self::USER_AGENT => write!(f, "user-agent"),
            Self::VARY => write!(f, "vary"),
            Self::VIA => write!(f, "via"),
            Self::WARNING => write!(f, "warning"),
            Self::WWW_AUTHENTICATE => write!(f, "www-authenticate"),
            Self::X_CONTENT_TYPE_OPTIONS => write!(f, "x-content-type-options"),
            Self::X_DNS_PREFETCH_CONTROL => write!(f, "x-dns-prefetch-control"),
            Self::X_FRAME_OPTIONS => write!(f, "x-frame-options"),
            Self::X_XSS_PROTECTION => write!(f, "x-xss-protection"),
            // gRPC / Connect protocol headers.
            Self::GRPC_STATUS => write!(f, "grpc-status"),
            Self::GRPC_MESSAGE => write!(f, "grpc-message"),
            Self::GRPC_ENCODING => write!(f, "grpc-encoding"),
            Self::GRPC_ACCEPT_ENCODING => write!(f, "grpc-accept-encoding"),
            Self::GRPC_TIMEOUT => write!(f, "grpc-timeout"),
            Self::GRPC_STATUS_DETAILS_BIN => write!(f, "grpc-status-details-bin"),
            Self::CONNECT_PROTOCOL_VERSION => write!(f, "connect-protocol-version"),
            Self::CONNECT_TIMEOUT_MS => write!(f, "connect-timeout-ms"),
            Self::CONNECT_CONTENT_ENCODING => write!(f, "connect-content-encoding"),
            Self::CONNECT_ACCEPT_ENCODING => write!(f, "connect-accept-encoding"),
        }
    }
}

/// HTTP methods
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum SimpleMethod {
    HEAD,
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
    OPTIONS,
    CONNECT,
    TRACE,
    Custom(String),
}

impl core::fmt::Display for SimpleMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value())
    }
}

impl From<&str> for SimpleMethod {
    fn from(value: &str) -> Self {
        match value {
            "HEAD" => Self::HEAD,
            "CONNECT" => Self::CONNECT,
            "TRACE" => Self::TRACE,
            "GET" => Self::GET,
            "POST" => Self::POST,
            "PUT" => Self::PUT,
            "DELETE" => Self::DELETE,
            "PATCH" => Self::PATCH,
            "OPTION" | "OPTIONS" => Self::OPTIONS,
            _ => Self::Custom(value.into()),
        }
    }
}

impl From<String> for SimpleMethod {
    fn from(value: String) -> Self {
        match value.to_uppercase().as_str() {
            "GET" => Self::GET,
            "HEAD" => Self::HEAD,
            "POST" => Self::POST,
            "PUT" => Self::PUT,
            "DELETE" => Self::DELETE,
            "PATCH" => Self::PATCH,
            "TRACE" => Self::TRACE,
            "CONNECT" => Self::CONNECT,
            "OPTION" | "OPTIONS" => Self::OPTIONS,
            _ => Self::Custom(value),
        }
    }
}

impl SimpleMethod {
    fn value(&self) -> String {
        match self {
            Self::HEAD => "HEAD".into(),
            Self::GET => "GET".into(),
            Self::POST => "POST".into(),
            Self::PUT => "PUT".into(),
            Self::DELETE => "DELETE".into(),
            Self::PATCH => "PATCH".into(),
            Self::OPTIONS => "OPTIONS".into(),
            Self::CONNECT => "CONNECT".into(),
            Self::TRACE => "TRACE".into(),
            Self::Custom(inner) => inner.clone(),
        }
    }

    /// compares with string equivalent
    #[must_use]
    pub fn equal(&self, value: &str) -> bool {
        self.value() == value
    }
}

/// HTTP status
///
/// Can be converted to its numeral equivalent.
#[derive(Debug, Eq, PartialEq, PartialOrd, Clone)]
#[repr(u64)]
pub enum Status {
    Continue = 100,
    SwitchingProtocols = 101,
    Processing = 102,
    OK = 200,
    Created = 201,
    Accepted = 202,
    NonAuthoritativeInformation = 203,
    NoContent = 204,
    ResetContent = 205,
    PartialContent = 206,
    MultiStatus = 207,
    MultipleChoices = 300,
    MovedPermanently = 301,
    Found = 302,
    SeeOther = 303,
    NotModified = 304,
    UseProxy = 305,
    TemporaryRedirect = 307,
    PermanentRedirect = 308,
    BadRequest = 400,
    Unauthorized = 401,
    PaymentRequired = 402,
    Forbidden = 403,
    NotFound = 404,
    MethodNotAllowed = 405,
    NotAcceptable = 406,
    ProxyAuthenticationRequired = 407,
    RequestTimeout = 408,
    Conflict = 409,
    Gone = 410,
    LengthRequired = 411,
    PreconditionFailed = 412,
    PayloadTooLarge = 413,
    UriTooLong = 414,
    UnsupportedMediaType = 415,
    RangeNotSatisfiable = 416,
    ExpectationFailed = 417,
    ImATeapot = 418,
    UnprocessableEntity = 422,
    Locked = 423,
    FailedDependency = 424,
    UpgradeRequired = 426,
    PreconditionRequired = 428,
    TooManyRequests = 429,
    RequestHeaderFieldsTooLarge = 431,
    InternalServerError = 500,
    NotImplemented = 501,
    BadGateway = 502,
    ServiceUnavailable = 503,
    GatewayTimeout = 504,
    HttpVersionNotSupported = 505,
    InsufficientStorage = 507,
    NetworkAuthenticationRequired = 511,
    Numbered(usize, String),
    Text(String),
}

#[allow(clippy::recursive_format_impl)]
impl core::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Numbered(code, desc) => write!(f, "{code:} {desc:}"),
            Self::Text(code) => write!(f, "{code:}"),
            _ => write!(f, "{:}", self.status_line()),
        }
    }
}

impl Status {
    #[must_use]
    pub fn into_usize(self) -> usize {
        self.into()
    }
}

#[allow(clippy::from_over_into)]
impl Into<usize> for Status {
    fn into(self) -> usize {
        match self {
            Self::Text(_) => 0,
            Self::Numbered(code, _) => code,
            Self::Accepted => 202,
            Self::Continue => 100,
            Self::SwitchingProtocols => 101,
            Self::Processing => 102,
            Self::OK => 200,
            Self::Created => 201,
            Self::NonAuthoritativeInformation => 203,
            Self::NoContent => 204,
            Self::ResetContent => 205,
            Self::PartialContent => 206,
            Self::MultiStatus => 207,
            Self::MultipleChoices => 300,
            Self::MovedPermanently => 301,
            Self::Found => 302,
            Self::SeeOther => 303,
            Self::NotModified => 304,
            Self::UseProxy => 305,
            Self::TemporaryRedirect => 307,
            Self::PermanentRedirect => 308,
            Self::BadRequest => 400,
            Self::Unauthorized => 401,
            Self::PaymentRequired => 402,
            Self::Forbidden => 403,
            Self::NotFound => 404,
            Self::MethodNotAllowed => 405,
            Self::NotAcceptable => 406,
            Self::ProxyAuthenticationRequired => 407,
            Self::RequestTimeout => 408,
            Self::Conflict => 409,
            Self::Gone => 410,
            Self::LengthRequired => 411,
            Self::PreconditionFailed => 412,
            Self::PayloadTooLarge => 413,
            Self::UriTooLong => 414,
            Self::UnsupportedMediaType => 415,
            Self::RangeNotSatisfiable => 416,
            Self::ExpectationFailed => 417,
            Self::ImATeapot => 418,
            Self::UnprocessableEntity => 422,
            Self::Locked => 423,
            Self::FailedDependency => 424,
            Self::UpgradeRequired => 426,
            Self::PreconditionRequired => 428,
            Self::TooManyRequests => 429,
            Self::RequestHeaderFieldsTooLarge => 431,
            Self::InternalServerError => 500,
            Self::NotImplemented => 501,
            Self::BadGateway => 502,
            Self::ServiceUnavailable => 503,
            Self::GatewayTimeout => 504,
            Self::HttpVersionNotSupported => 505,
            Self::InsufficientStorage => 507,
            Self::NetworkAuthenticationRequired => 511,
        }
    }
}

impl From<String> for Status {
    fn from(value: String) -> Self {
        let values: Vec<&str> = value.split(' ').collect();

        let target = if values.len() > 1 {
            values[0]
        } else {
            value.as_str()
        };

        match target.parse::<usize>() {
            Ok(inner) => match inner {
                100 => Self::Continue,
                101 => Self::SwitchingProtocols,
                102 => Self::Processing,
                200 => Self::OK,
                201 => Self::Created,
                202 => Self::Accepted,
                203 => Self::NonAuthoritativeInformation,
                204 => Self::NoContent,
                205 => Self::ResetContent,
                206 => Self::PartialContent,
                207 => Self::MultiStatus,
                300 => Self::MultipleChoices,
                301 => Self::MovedPermanently,
                302 => Self::Found,
                303 => Self::SeeOther,
                304 => Self::NotModified,
                305 => Self::UseProxy,
                307 => Self::TemporaryRedirect,
                308 => Self::PermanentRedirect,
                400 => Self::BadRequest,
                401 => Self::Unauthorized,
                402 => Self::PaymentRequired,
                403 => Self::Forbidden,
                404 => Self::NotFound,
                405 => Self::MethodNotAllowed,
                406 => Self::NotAcceptable,
                407 => Self::ProxyAuthenticationRequired,
                408 => Self::RequestTimeout,
                409 => Self::Conflict,
                410 => Self::Gone,
                411 => Self::LengthRequired,
                412 => Self::PreconditionFailed,
                413 => Self::PayloadTooLarge,
                414 => Self::UriTooLong,
                415 => Self::UnsupportedMediaType,
                416 => Self::RangeNotSatisfiable,
                417 => Self::ExpectationFailed,
                418 => Self::ImATeapot,
                422 => Self::UnprocessableEntity,
                423 => Self::Locked,
                424 => Self::FailedDependency,
                426 => Self::UpgradeRequired,
                428 => Self::PreconditionRequired,
                429 => Self::TooManyRequests,
                431 => Self::RequestHeaderFieldsTooLarge,
                500 => Self::InternalServerError,
                501 => Self::NotImplemented,
                502 => Self::BadGateway,
                503 => Self::ServiceUnavailable,
                504 => Self::GatewayTimeout,
                505 => Self::HttpVersionNotSupported,
                507 => Self::InsufficientStorage,
                511 => Self::NetworkAuthenticationRequired,
                _ => Self::Numbered(inner, value),
            },
            Err(err) => {
                tracing::error!(
                    "Failed to convert string to Status: {:?} -> {:?}",
                    &value,
                    err
                );
                Self::Text(value)
            }
        }
    }
}

impl Status {
    /// Returns status' full description
    #[must_use]
    pub fn status_line(&self) -> String {
        match self {
            Self::Continue => "100 Continue".into(),
            Self::SwitchingProtocols => "101 Switching Protocols".into(),
            Self::Processing => "102 Processing".into(),
            Self::OK => "200 Ok".into(),
            Self::Created => "201 Created".into(),
            Self::Accepted => "202 Accepted".into(),
            Self::NonAuthoritativeInformation => "203 Non Authoritative Information".into(),
            Self::NoContent => "204 No Content".into(),
            Self::ResetContent => "205 Reset Content".into(),
            Self::PartialContent => "206 Partial Content".into(),
            Self::MultiStatus => "207 Multi Status".into(),
            Self::MultipleChoices => "300 Multiple Choices".into(),
            Self::MovedPermanently => "301 Moved Permanently".into(),
            Self::Found => "302 Found".into(),
            Self::SeeOther => "303 See Other".into(),
            Self::NotModified => "304 Not Modified".into(),
            Self::UseProxy => "305 Use Proxy".into(),
            Self::TemporaryRedirect => "307 Temporary Redirect".into(),
            Self::PermanentRedirect => "308 Permanent Redirect".into(),
            Self::BadRequest => "400 Bad Request".into(),
            Self::Unauthorized => "401 Unauthorized".into(),
            Self::PaymentRequired => "402 Payment Required".into(),
            Self::Forbidden => "403 Forbidden".into(),
            Self::NotFound => "404 Not Found".into(),
            Self::MethodNotAllowed => "405 Method Not Allowed".into(),
            Self::NotAcceptable => "406 Not Acceptable".into(),
            Self::ProxyAuthenticationRequired => "407 Proxy Authentication Required".into(),
            Self::RequestTimeout => "408 Request Timeout".into(),
            Self::Conflict => "409 Conflict".into(),
            Self::Gone => "410 Gone".into(),
            Self::LengthRequired => "411 Length Required".into(),
            Self::PreconditionFailed => "412 Precondition Failed".into(),
            Self::PayloadTooLarge => "413 Payload Too Large".into(),
            Self::UriTooLong => "414 URI Too Long".into(),
            Self::UnsupportedMediaType => "415 Unsupported Media Type".into(),
            Self::RangeNotSatisfiable => "416 Range Not Satisfiable".into(),
            Self::ExpectationFailed => "417 Expectation Failed".into(),
            Self::ImATeapot => "418 I'm A Teapot".into(),
            Self::UnprocessableEntity => "422 Unprocessable Entity".into(),
            Self::Locked => "423 Locked".into(),
            Self::FailedDependency => "424 Failed Dependency".into(),
            Self::UpgradeRequired => "426 Upgrade Required".into(),
            Self::PreconditionRequired => "428 Precondition Required".into(),
            Self::TooManyRequests => "429 Too Many Requests".into(),
            Self::RequestHeaderFieldsTooLarge => "431 Request Header Fields Too Large".into(),
            Self::InternalServerError => "500 Internal Server Error".into(),
            Self::NotImplemented => "501 Not Implemented".into(),
            Self::BadGateway => "502 Bad Gateway".into(),
            Self::ServiceUnavailable => "503 Service Unavailable".into(),
            Self::GatewayTimeout => "504 Gateway Timeout".into(),
            Self::HttpVersionNotSupported => "505 Http Version Not Supported".into(),
            Self::InsufficientStorage => "507 Insufficient Storage".into(),
            Self::NetworkAuthenticationRequired => "511 Network Authentication Required".into(),
            Self::Numbered(code, description) => format!("{code} {description}"),
            Self::Text(description) => description.clone(),
        }
    }
}

/// `ActUrl` represents a url string and query parameters hashmap
#[derive(Clone, Debug)]
pub struct SimpleUrl {
    pub url: String,
    pub url_only: bool,
    pub matcher: Option<regex::Regex>,
    pub params: Option<Vec<String>>,
    pub queries: Option<BTreeMap<String, String>>,
}

impl Eq for SimpleUrl {}

impl PartialEq for SimpleUrl {
    fn eq(&self, other: &Self) -> bool {
        self.url == other.url
    }
}

impl core::fmt::Display for SimpleUrl {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.url)
    }
}

static CAPTURE_QUERY: &str = r"\?.*";
static CAPTURE_PATH: &str = r".*\?";
static QUERY_REPLACER: &str = r"(?P<$p>[^//|/?]+)";
static CAPTURE_PARAM_STR: &str = r"\{(?P<p>([A-z|0-9|_])+)\}";
static CAPTURE_QUERY_KEY_VALUE: &str = r"((?P<qk>[^&]+)=(?P<qv>[^&]+))*";

#[allow(unused)]
impl SimpleUrl {
    #[must_use]
    pub fn new(
        url_only: bool,
        request_url: String,
        matcher: regex::Regex,
        params: Vec<String>,
        query: BTreeMap<String, String>,
    ) -> Self {
        Self {
            url_only,
            url: request_url,
            queries: Some(query),
            params: Some(params),
            matcher: Some(matcher),
        }
    }

    /// `url_only` indicates you wish to represent a URL only where the Url
    /// will not have queries or parameters to be extracted.
    /// Generally you will use this on the server side when representing
    /// a request with no queries or parameters.
    pub fn url_only<S: Into<String>>(request_url: S) -> Self {
        Self {
            url: request_url.into(),
            url_only: true,
            matcher: None,
            queries: None,
            params: None,
        }
    }

    /// The path portion of the request target: everything before the first `?`.
    ///
    /// Use this for a log line. The full `url` carries the query string, and a
    /// query can hold a token (issue #1390).
    #[must_use]
    pub fn path(&self) -> &str {
        Self::path_of(&self.url)
    }

    fn path_of(url: &str) -> &str {
        url.split_once('?').map_or(url, |(path, _)| path)
    }

    /// `url_with_query` is used when parsing a url with queries
    /// e.g service.com/path/{param1}/{param2}?key=value&..
    /// this will extract these out into the `SimpleUrl` constructs.
    ///
    /// This is the method to use when constructing your `ServiceAction`
    /// has it lets you match against specific paths, queries and parameters.
    ///
    /// A unique thing to note is the query part of a url (?key=value&..)
    /// will be extracted and matched against the url when checking
    /// both `SimpleURL::match_url` and `SimpleURL::extract_matched_url`
    /// this means the matched URL must match the queries as well except in
    /// the cases where the value part of your query `key={value}` is a `*`
    /// which allows you to match any with the condition the key is present.
    pub fn url_with_query<S: Into<String>>(request_url: S) -> Self {
        let request_url_str = request_url.into();
        let params = Self::capture_url_params(&request_url_str);
        let matcher = Self::capture_path_pattern(&request_url_str);
        let queries = Self::capture_query_hashmap(&request_url_str);

        // Log the path and the query keys, never a query value: a query can
        // hold a token (issue #1390).
        let query_keys: Option<Vec<&str>> = queries
            .as_ref()
            .map(|query| query.keys().map(String::as_str).collect());
        tracing::trace!(
            "request_path: {:?}, params={:?}, matcher={:?}, query_keys={:?}",
            Self::path_of(&request_url_str),
            params,
            matcher,
            query_keys
        );

        Self {
            params,
            queries,
            url_only: false,
            url: request_url_str,
            matcher: Some(matcher),
        }
    }

    #[must_use]
    pub fn extract_matched_url(&self, target: &str) -> (bool, Option<BTreeMap<String, String>>) {
        let (matched_uri_regex, params): (bool, Option<BTreeMap<String, String>>) =
            match &self.matcher {
                Some(inner) => {
                    if inner.is_match(target) {
                        let extracted_params: Vec<String> = inner
                            .captures_iter(target)
                            .flat_map(|cap| {
                                let mut captures: Vec<String> = Vec::new();

                                // since the 0 index is always the full string
                                // then start capture from index 1.
                                for index in (1..cap.len()) {
                                    if let Some(item) = cap.get(index) {
                                        captures.push(String::from(item.as_str()));
                                        continue;
                                    }
                                    break;
                                }

                                captures
                            })
                            .collect();

                        if self.params.is_none() {
                            (true, None)
                        } else {
                            match self.merge_params(&extracted_params) {
                                Some(params) => (true, Some(params)),
                                None => (false, None),
                            }
                        }
                    } else {
                        (false, None)
                    }
                }
                None => (self.url == target, None),
            };

        if self.url_only {
            return (matched_uri_regex, None);
        }

        if matched_uri_regex {
            return (self.match_queries(target), params);
        }

        (false, params)
    }

    fn merge_params(&self, extracted: &[String]) -> Option<BTreeMap<String, String>> {
        match &self.params {
            Some(inner) => {
                if inner.len() != extracted.len() {
                    return None;
                }

                let mut items: BTreeMap<String, String> = BTreeMap::new();
                for index in (0..inner.len()) {
                    let key = inner[index].clone();
                    let value = extracted[index].clone();
                    items.insert(key, value);
                }
                Some(items)
            }
            None => None,
        }
    }

    #[must_use]
    pub fn matches_other(&self, target: &Self) -> bool {
        let matched_uri_regex = match &self.matcher {
            Some(inner) => inner.is_match(&target.url),
            None => self.url == target.url,
        };

        if self.url_only {
            return matched_uri_regex;
        }

        if !matched_uri_regex {
            return false;
        }

        self.match_queries_tree(&target.queries)
    }

    #[must_use]
    pub fn matches_url(&self, target: &str) -> bool {
        let matched_uri_regex = match &self.matcher {
            Some(inner) => inner.is_match(target),
            None => self.url == target,
        };

        if self.url_only {
            return matched_uri_regex;
        }

        if !matched_uri_regex {
            return false;
        }

        self.match_queries(target)
    }

    #[must_use]
    pub fn match_queries(&self, target: &str) -> bool {
        let target_queries = Self::capture_query_hashmap(target);
        self.match_queries_tree(&target_queries)
    }

    #[must_use]
    pub fn match_queries_tree(&self, target_queries: &Option<BTreeMap<String, String>>) -> bool {
        if self.queries.is_none() && target_queries.is_none() {
            return true;
        }
        if self.queries.is_none() && target_queries.is_some() {
            return false;
        }
        if self.queries.is_some() && target_queries.is_none() {
            return false;
        }

        match &self.queries {
            Some(inner) => match target_queries {
                Some(extracted_queries) => {
                    let mut found = true;
                    for (expected_key, expected_value) in inner {
                        if let Some(value) = extracted_queries.get(expected_key) {
                            if expected_value != value && expected_value != "*" {
                                found = false;
                                break;
                            }
                            continue;
                        }

                        found = false;
                        break;
                    }
                    found
                }
                None => false,
            },
            None => false,
        }
    }

    /// Capture URL parameters from a pattern string.
    ///
    /// # Panics
    /// Panics if the regex pattern is invalid (should never happen with the built-in pattern).
    #[must_use]
    pub fn capture_url_params(url: &str) -> Option<Vec<String>> {
        let re = Regex::new(CAPTURE_PARAM_STR).unwrap();
        let params: Vec<String> = re
            .captures_iter(url)
            .filter_map(|cap| cap.name("p").map(|p| String::from(p.as_str())))
            .collect();

        if params.is_empty() {
            return None;
        }
        Some(params)
    }

    /// Capture path pattern and build a regex matcher.
    ///
    /// # Panics
    /// Panics if the URL pattern cannot be compiled into a valid regex.
    pub fn capture_path_pattern(url: &str) -> regex::Regex {
        let re = Regex::new(CAPTURE_PARAM_STR).unwrap();
        let query_regex = Regex::new(CAPTURE_QUERY).unwrap();
        let pattern = query_regex.replace(url, "");
        let pattern = re.replace_all(&pattern, QUERY_REPLACER);
        let url_pattern = match Regex::new(&pattern) {
            Ok(item) => Ok(item),
            Err(err) => match &err {
                regex::Error::Syntax(detail) => {
                    tracing::error!("Regex syntax error occurred: {:?} -> {:?}", detail, err);
                    let escaped_url = regex::escape(&pattern);
                    Regex::new(&escaped_url)
                }
                _ => Err(err),
            },
        };
        url_pattern.expect("Should have created url matcher")
    }

    /// Capture query parameters from a URL into a hashmap.
    ///
    /// # Panics
    /// Panics if the regex patterns are invalid (should never happen with built-in patterns).
    #[must_use]
    pub fn capture_query_hashmap(url: &str) -> Option<BTreeMap<String, String>> {
        let re = Regex::new(CAPTURE_QUERY_KEY_VALUE).unwrap();
        let path_regex = Regex::new(CAPTURE_PATH).unwrap();
        let only_query_parameters = path_regex.replace(url, "");

        let queries: BTreeMap<String, String> = re
            .captures_iter(&only_query_parameters)
            .filter_map(|cap| {
                if let Some(query_key) = cap.name("qk") {
                    let query_value = match cap.name("qv") {
                        Some(v) => String::from(v.as_str()),
                        None => String::new(),
                    };
                    return Some((String::from(query_key.as_str()), query_value));
                }
                None
            })
            .collect();

        if queries.is_empty() {
            return None;
        }
        Some(queries)
    }
}

pub struct SimpleOutgoingResponse {
    pub proto: Proto,
    pub status: Status,
    pub headers: SimpleHeaders,
    pub body: Option<SendSafeBody>,
    /// HTTP/1.1 trailers (chunked mode only). Empty by default; a writer emits a
    /// trailers part iff `!trailers.is_empty()` (Decision 12 §3 / Decided Details
    /// #2 — "no trailers" vs "empty trailers" is wire-indistinguishable, so a plain
    /// `SimpleHeaders` rather than `Option`). Connect uses `Trailer-`-prefixed
    /// headers and gRPC-Web an in-body `0x80` frame instead; this exists for
    /// protocol completeness.
    pub trailers: SimpleHeaders,
}

impl SimpleOutgoingResponse {
    #[must_use]
    pub fn builder() -> SimpleOutgoingResponseBuilder {
        SimpleOutgoingResponseBuilder::default()
    }

    /// Create an empty response with status 200 OK and Content-Length: 0.
    ///
    /// # Panics
    /// Panics if building the response fails (should never happen with this configuration).
    #[must_use]
    pub fn empty() -> Self {
        SimpleOutgoingResponseBuilder::default()
            .with_status(Status::OK)
            .add_header(SimpleHeader::CONTENT_LENGTH, "0")
            .build()
            .unwrap()
    }
}

#[derive(Default)]
pub struct SimpleOutgoingResponseBuilder {
    proto: Option<Proto>,
    status: Option<Status>,
    headers: Option<SimpleHeaders>,
    body: Option<SendSafeBody>,
    trailers: Option<SimpleHeaders>,
}

pub type SimpleResponseResult<T> = std::result::Result<T, SimpleResponseError>;

#[derive(From, Debug)]
pub enum SimpleResponseError {
    StatusIsRequired,
    StringConversion(TryIntoStringError),
}

impl std::error::Error for SimpleResponseError {}

impl core::fmt::Display for SimpleResponseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl SimpleOutgoingResponseBuilder {
    #[must_use]
    pub fn with_proto(mut self, proto: Proto) -> Self {
        self.proto = Some(proto);
        self
    }
    #[must_use]
    pub fn with_status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    #[must_use]
    pub fn with_body(mut self, body: SendSafeBody) -> Self {
        self.body = Some(body);
        self
    }

    #[must_use]
    pub fn with_body_stream(mut self, body: BoxedSendableDataIterator<BoxedError>) -> Self {
        self.body = Some(SendSafeBody::Stream(Some(body)));
        self
    }

    #[must_use]
    pub fn with_body_bytes<S: Into<Vec<u8>>>(mut self, body: S) -> Self {
        self.body = Some(SendSafeBody::Bytes(body.into()));
        self
    }

    #[must_use]
    pub fn with_body_string<S: Into<String>>(mut self, body: S) -> Self {
        self.body = Some(SendSafeBody::Text(body.into()));
        self
    }

    #[must_use]
    pub fn with_headers(mut self, headers: SimpleHeaders) -> Self {
        self.headers = Some(headers);
        self
    }

    #[must_use]
    pub fn add_header<H: Into<SimpleHeader>, S: Into<String>>(mut self, key: H, value: S) -> Self {
        let mut headers = self.headers.unwrap_or_default();

        let actual_key = key.into();
        if let Some(values) = headers.get_mut(&actual_key) {
            values.push(value.into());
        } else {
            headers.insert(actual_key, vec![value.into()]);
        }

        self.headers = Some(headers);
        self
    }

    /// Set the response trailers (chunked-mode HTTP/1.1). Emitted iff non-empty.
    #[must_use]
    pub fn with_trailers(mut self, trailers: SimpleHeaders) -> Self {
        self.trailers = Some(trailers);
        self
    }

    /// Append a single trailer value (chunked-mode HTTP/1.1).
    #[must_use]
    pub fn add_trailer<H: Into<SimpleHeader>, S: Into<String>>(mut self, key: H, value: S) -> Self {
        let mut trailers = self.trailers.unwrap_or_default();

        let actual_key = key.into();
        if let Some(values) = trailers.get_mut(&actual_key) {
            values.push(value.into());
        } else {
            trailers.insert(actual_key, vec![value.into()]);
        }

        self.trailers = Some(trailers);
        self
    }

    /// Builds the outgoing HTTP response.
    ///
    /// # Errors
    /// Returns an error if the status is not set or if building fails.
    pub fn build(self) -> SimpleResponseResult<SimpleOutgoingResponse> {
        let Some(status) = self.status else {
            return Err(SimpleResponseError::StatusIsRequired);
        };

        let mut headers = self.headers.unwrap_or_default();
        let proto = self.proto.unwrap_or(Proto::HTTP11);
        let body = self.body.unwrap_or(SendSafeBody::None);

        match &body {
            SendSafeBody::Bytes(inner) => {
                let content_length = inner
                    .len()
                    .try_into_string()
                    .map_err(SimpleResponseError::StringConversion)?;

                if let Some(header_values) = headers.get_mut(&SimpleHeader::CONTENT_LENGTH) {
                    header_values.push(content_length);
                } else {
                    headers.insert(SimpleHeader::CONTENT_LENGTH, vec![content_length]);
                }
            }
            SendSafeBody::Text(inner) => {
                let content_length = inner
                    .len()
                    .try_into_string()
                    .map_err(SimpleResponseError::StringConversion)?;

                if let Some(header_values) = headers.get_mut(&SimpleHeader::CONTENT_LENGTH) {
                    header_values.push(content_length);
                } else {
                    headers.insert(SimpleHeader::CONTENT_LENGTH, vec![content_length]);
                }
            }
            // Only `ChunkedStream` is chunk-framed by the response renderer
            // (`Http11ResState::ChunkedBodyStreaming`). `Stream`/`LineFeedStream`
            // emit raw bytes delimited by connection close, and `SseStream` has
            // its own event framing — none declare a Transfer-Encoding.
            SendSafeBody::ChunkedStream(_) => {
                ensure_chunked_transfer_encoding(&mut headers);
            }
            // Absent body → DO NOT auto-add `Content-Length`. A streaming
            // response (SSE, long-poll, chunked) is delimited by its framing or
            // by connection close, not a declared length; a `Content-Length: 0`
            // makes clients treat the body as complete and ignore everything
            // streamed afterwards. An explicit `Content-Length` (e.g. from
            // `empty()`) set on the headers is preserved untouched.
            SendSafeBody::None
            | SendSafeBody::Stream(_)
            | SendSafeBody::LineFeedStream(_)
            | SendSafeBody::SseStream(_) => {}
        }

        Ok(SimpleOutgoingResponse {
            body: Some(body),
            proto,
            status,
            headers,
            trailers: self.trailers.unwrap_or_default(),
        })
    }
}

/// Advertise chunked transfer-coding on a head whose body will be rendered with
/// chunked framing.
///
/// WHY: the streaming request renderer (`Http11RequestBodyIterator`) always
/// frames `Stream`/`ChunkedStream`/`LineFeedStream` bodies as chunked
/// (`{len:x}\r\n…\r\n`, terminated by `0\r\n\r\n`). If the head advertises
/// neither `Content-Length` nor `Transfer-Encoding`, a receiver treats the
/// request as bodyless (see the request parser's fallthrough), drops the framed
/// bytes, and mishandles the `Expect: 100-continue` handshake.
///
/// WHAT: ensures `Transfer-Encoding: chunked` is present (as the last coding)
/// and removes any `Content-Length` — RFC 7230 §3.3.3 forbids both together.
///
/// HOW: idempotent — a head that already declares `chunked` is left untouched;
/// a non-chunked `Transfer-Encoding` (e.g. `gzip`) gets `chunked` appended last.
pub fn ensure_chunked_transfer_encoding(headers: &mut SimpleHeaders) {
    headers.remove(&SimpleHeader::CONTENT_LENGTH);

    let already_chunked = headers
        .get(&SimpleHeader::TRANSFER_ENCODING)
        .is_some_and(|values| values.iter().any(|v| v.eq_ignore_ascii_case(CHUNKED_VALUE)));
    if already_chunked {
        return;
    }

    headers
        .entry(SimpleHeader::TRANSFER_ENCODING)
        .or_default()
        .push(CHUNKED_VALUE.to_string());
}

pub type SimpleRequestResult<T> = std::result::Result<T, SimpleRequestError>;

#[derive(Debug, Clone)]
pub struct RequestDescriptor {
    pub proto: Proto,
    pub request_url: SimpleUrl,
    pub request_uri: Uri,
    pub headers: SimpleHeaders,
    pub method: SimpleMethod,
}

pub struct SimpleIncomingRequest {
    pub proto: Proto,
    pub request_uri: Uri,
    pub request_url: SimpleUrl,
    pub body: Option<SendSafeBody>,
    /// Readiness of a pushable request body's pipe (feature 05), so the writer
    /// task can park on a push/close instead of polling. `None` for every other
    /// body kind.
    pub body_readiness: Option<BodyReadiness>,
    pub headers: SimpleHeaders,
    pub method: SimpleMethod,
    pub extensions: Option<ClientExtensions>,
    /// Connection-scoped metadata (peer, TLS, ALPN, …) shared across every
    /// request on the connection. Populated once per connection by the front
    /// end at accept/handshake time; an empty default for directly-built
    /// requests (tests, wasm client rendering) — additive, no behavior change
    /// (Decision 12 §13 of spec 41-connectrpc).
    pub connection: Arc<ConnectionContext>,
}

impl core::fmt::Debug for SimpleIncomingRequest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SimpleIncomingRequest")
            .field("proto", &self.proto)
            .field("request_uri", &self.request_uri)
            .field("request_url", &self.request_url)
            .field("body", &self.body)
            // The pipe readiness is an opaque trait object without `Debug`; show
            // presence only.
            .field("body_readiness", &self.body_readiness.is_some())
            .field("headers", &self.headers)
            .field("method", &self.method)
            .field("extensions", &self.extensions)
            .field("connection", &self.connection)
            .finish()
    }
}

struct IncomingBodyReadWake(Arc<dyn Fn() -> Option<ReadWakeSource> + Send + Sync>);

impl SimpleIncomingRequest {
    /// Supplies a readiness registration when the handler starts reading this body's bytes.
    pub fn set_body_read_wake_source(
        &mut self,
        open: impl Fn() -> Option<ReadWakeSource> + Send + Sync + 'static,
    ) {
        self.extensions
            .get_or_insert_with(ClientExtensions::default)
            .insert(IncomingBodyReadWake(Arc::new(open)));
    }

    /// Takes the incoming body and parks reads until the connection has more bytes.
    ///
    /// A request built in memory can supply a body without a socket readiness source.
    #[must_use]
    pub fn take_async_body(&mut self) -> Option<AsyncSendSafeBody> {
        let body = AsyncSendSafeBody::from(self.body.take()?);
        let source = self
            .extensions
            .as_ref()
            .and_then(|extensions| extensions.get::<IncomingBodyReadWake>())
            .and_then(|source| (source.0)());
        Some(match source {
            Some(source) => body.with_read_wake(source),
            None => body,
        })
    }

    #[must_use]
    pub fn builder() -> SimpleIncomingRequestBuilder {
        SimpleIncomingRequestBuilder::default()
    }

    #[must_use]
    pub fn descriptor(&self) -> RequestDescriptor {
        RequestDescriptor {
            proto: self.proto.clone(),
            request_url: self.request_url.clone(),
            request_uri: self.request_uri.clone(),
            headers: self.headers.clone(),
            method: self.method.clone(),
        }
    }
}

#[derive(Default)]
pub struct SimpleIncomingRequestBuilder {
    proto: Option<Proto>,
    req_uri: Option<Uri>,
    url: Option<SimpleUrl>,
    body: Option<SendSafeBody>,
    body_readiness: Option<BodyReadiness>,
    method: Option<SimpleMethod>,
    headers: Option<SimpleHeaders>,
    extensions: Option<ClientExtensions>,
    connection: Option<Arc<ConnectionContext>>,
    /// True when the headers already describe the wire truth (a parsed request).
    /// The builder then keeps them as they are instead of deriving framing
    /// headers from the body.
    preserve_headers: bool,
}

impl SimpleIncomingRequestBuilder {
    #[must_use]
    pub fn with_plain_url<S: Into<String>>(mut self, url: S) -> Self {
        self.url = Some(SimpleUrl::url_only(url.into()));
        self
    }

    #[must_use]
    pub fn with_parsed_url<S: Into<String>>(mut self, url: S) -> Self {
        self.url = Some(SimpleUrl::url_with_query(url.into()));
        self
    }

    #[must_use]
    pub fn with_uri(mut self, uri: Uri) -> Self {
        self.req_uri = Some(uri);
        self
    }

    #[must_use]
    pub fn with_url(mut self, url: SimpleUrl) -> Self {
        self.url = Some(url);
        self
    }

    #[must_use]
    pub fn with_some_body(mut self, body: Option<SendSafeBody>) -> Self {
        self.body = body;
        self
    }

    /// Attaches the pushed body's pipe readiness source, so the writer can park
    /// on `TaskStatus::Depends(readiness)` instead of a back-off timer when the
    /// producer stalls. Only set for pushable request bodies.
    #[must_use]
    pub fn with_body_readiness(mut self, readiness: BodyReadiness) -> Self {
        self.body_readiness = Some(readiness);
        self
    }

    #[must_use]
    pub fn with_proto(mut self, proto: Proto) -> Self {
        self.proto = Some(proto);
        self
    }

    #[must_use]
    pub fn with_body(mut self, body: SendSafeBody) -> Self {
        self.body = Some(body);
        self
    }

    #[must_use]
    pub fn with_body_stream(mut self, body: BoxedSendableDataIterator<BoxedError>) -> Self {
        self.body = Some(SendSafeBody::Stream(Some(body)));
        self
    }

    #[must_use]
    pub fn with_body_bytes<S: Into<Vec<u8>>>(mut self, body: S) -> Self {
        self.body = Some(SendSafeBody::Bytes(body.into()));
        self
    }

    #[must_use]
    pub fn with_body_string<S: Into<String>>(mut self, body: S) -> Self {
        self.body = Some(SendSafeBody::Text(body.into()));
        self
    }

    #[must_use]
    pub fn with_headers(mut self, headers: SimpleHeaders) -> Self {
        self.headers = Some(headers);
        self
    }

    /// Keep the headers exactly as set. Use this for a parsed request, whose
    /// wire headers (for example `Content-Length`) must not be derived again
    /// from the body.
    #[must_use]
    pub fn with_preserved_headers(mut self) -> Self {
        self.preserve_headers = true;
        self
    }

    #[must_use]
    pub fn add_header<H: Into<SimpleHeader>, S: Into<String>>(mut self, key: H, value: S) -> Self {
        let mut headers = self.headers.unwrap_or_default();

        let actual_key = key.into();
        let actual_value: String = value.into();
        let actual_value_parts: Vec<String> =
            split_header_list(&actual_key, &actual_value).collect();

        if let Some(values) = headers.get_mut(&actual_key) {
            values.extend(actual_value_parts);
        } else {
            headers.insert(actual_key, actual_value_parts);
        }

        self.headers = Some(headers);
        self
    }

    /// Adds a header with a raw string value without splitting on commas.
    ///
    /// Use this for headers that contain comma-separated values as a single string
    /// (e.g., Sec-WebSocket-Protocol).
    #[must_use]
    pub fn add_header_raw<H: Into<SimpleHeader>, S: Into<String>>(
        mut self,
        key: H,
        value: S,
    ) -> Self {
        let mut headers = self.headers.unwrap_or_default();

        let actual_key = key.into();
        let actual_value: String = value.into();

        if let Some(values) = headers.get_mut(&actual_key) {
            values.push(actual_value);
        } else {
            headers.insert(actual_key, vec![actual_value]);
        }

        self.headers = Some(headers);
        self
    }

    #[must_use]
    pub fn with_method(mut self, method: SimpleMethod) -> Self {
        self.method = Some(method);
        self
    }

    #[must_use]
    pub fn with_extensions(mut self, extensions: ClientExtensions) -> Self {
        self.extensions = Some(extensions);
        self
    }

    /// Attaches the connection-scoped context (peer, TLS, ALPN, …) the front
    /// end built at accept/handshake time. Omitting it yields an empty default.
    #[must_use]
    pub fn with_connection(mut self, connection: Arc<ConnectionContext>) -> Self {
        self.connection = Some(connection);
        self
    }

    /// Builds the incoming HTTP request.
    ///
    /// # Errors
    /// Returns an error if the URL is not provided or if building fails.
    pub fn build(self) -> SimpleRequestResult<SimpleIncomingRequest> {
        let Some(request_url) = self.url else {
            return Err(SimpleRequestError::NoURLProvided);
        };

        let req_uri = if let Some(uri) = self.req_uri {
            uri
        } else {
            Uri::parse(request_url.url.as_str()).map_err(SimpleRequestError::InvalidURI)?
        };

        let mut headers = self.headers.unwrap_or_default();
        let proto = self.proto.unwrap_or(Proto::HTTP11);
        let method = self.method.unwrap_or(SimpleMethod::GET);
        let body = self.body.unwrap_or(SendSafeBody::None);

        // A parsed request carries its wire headers. Deriving framing headers
        // from the body here would drop a parsed `Content-Length` and corrupt
        // the next keep-alive request, so skip it when the caller asks.
        if !self.preserve_headers {
            match &body {
                SendSafeBody::Bytes(inner) => {
                    let content_length = inner
                        .len()
                        .try_into_string()
                        .map_err(SimpleRequestError::StringConversion)?;

                    // Always replace Content-Length - it must be a single value
                    headers.insert(SimpleHeader::CONTENT_LENGTH, vec![content_length]);
                }
                SendSafeBody::Text(inner) => {
                    let content_length = inner
                        .len()
                        .try_into_string()
                        .map_err(SimpleRequestError::StringConversion)?;

                    // Always replace Content-Length - it must be a single value
                    headers.insert(SimpleHeader::CONTENT_LENGTH, vec![content_length]);
                }
                // All three streaming request bodies are chunk-framed by
                // `Http11RequestBodyIterator`, so the head must advertise it.
                SendSafeBody::Stream(_)
                | SendSafeBody::ChunkedStream(_)
                | SendSafeBody::LineFeedStream(_) => {
                    ensure_chunked_transfer_encoding(&mut headers);
                }
                // Absent body → DO NOT auto-add `Content-Length: 0`. A bodyless
                // request (e.g. a GET, or a WebSocket upgrade) must not declare a
                // body; strict servers (Firefox's WebDriver BiDi, the `websockets`
                // lib) reject a GET carrying `Content-Length` as "unsupported
                // request body" (Chromium's CDP tolerates it). An explicitly-set
                // `Content-Length` is preserved.
                //
                // SSE is a response-only body; the request renderer emits no
                // framing for it, so no Transfer-Encoding is declared.
                SendSafeBody::None | SendSafeBody::SseStream(_) => {}
            }
        }

        Ok(SimpleIncomingRequest {
            body: Some(body),
            body_readiness: self.body_readiness,
            request_uri: req_uri,
            proto,
            request_url,
            method,
            headers,
            extensions: self.extensions,
            connection: self.connection.unwrap_or_default(),
        })
    }
}

pub enum Http11RequestDescriptorState {
    /// Stating variant of the rendering of a HTTP 1.1 request
    /// when this starts it renders the starting line of your request.
    /// e.g GET location:port HTTP/1.1
    ///
    /// Once done it moves state to the `Http11ReqState::Headers` variant.
    Intro(RequestDescriptor),

    /// Second state which renders the headers of a request to the iterator
    /// as the next value.
    ///
    /// Once done it moves state to the `Http11ReqState::Body` variant.
    Headers(RequestDescriptor),

    /// The final state of the rendering which once read ends the iterator.
    End,
}

/// [`Http11RequestDescriptorIterator`] represents the rendering of a `HTTP`
/// request via an Iterator pattern that supports both sync and async
/// contexts.
pub struct Http11RequestDescriptorIterator(Option<Http11RequestDescriptorState>);

impl Http11RequestDescriptorIterator {
    #[must_use]
    pub fn new(request: RequestDescriptor) -> Self {
        Self(Some(Http11RequestDescriptorState::Intro(request)))
    }
}

impl Iterator for Http11RequestDescriptorIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        let _span = tracing::span!(tracing::Level::TRACE, "next").entered();
        match self.0.take()? {
            Http11RequestDescriptorState::Intro(request) => {
                let method = request.method.clone();
                // Use path+query for HTTP/1.1 request line, not the full URL
                let path = request.request_uri.path_and_query().to_string();
                // switch state to headers
                self.0 = Some(Http11RequestDescriptorState::Headers(request));

                // generate HTTP 1.1 intro
                let http_intro_string = format!("{method} {path} HTTP/1.1\r\n");

                Some(Ok(http_intro_string.into_bytes()))
            }
            Http11RequestDescriptorState::Headers(request) => {
                // HTTP 1.1 requires atleast 1 header in the request being generated
                let borrowed_headers = &request.headers;
                if borrowed_headers.is_empty() {
                    // tell the iterator we want it to end
                    self.0 = Some(Http11RequestDescriptorState::End);

                    return Some(Err(Http11RenderError::HeadersRequired));
                }

                let mut encoded_headers: Vec<String> = borrowed_headers
                    .iter()
                    .map(|(key, value)| {
                        let joined_value = value.join(", ");
                        format!("{key}: {joined_value}\r\n")
                    })
                    .collect();

                // add CLRF for ending header
                encoded_headers.push("\r\n".into());

                // switch state to body rendering next
                self.0 = Some(Http11RequestDescriptorState::End);

                // join all intermediate with CLRF (last
                // element does not get it hence why we do it above)
                Some(Ok(encoded_headers.join("").into_bytes()))
            }
            // Ends the iterator
            Http11RequestDescriptorState::End => None,
        }
    }
}

pub enum Http11RequestBodyState {
    /// Start state which starts rendering the body of the request
    /// this variant is unique because depending on the body type it can
    /// go to the End variant or the `BodyStreaming` variant.
    ///
    /// Once done it moves state to the `Http11ReqState::BodyStream`
    ///  or `Http11ReqState::End` variant.
    Intro(Box<SimpleIncomingRequest>),

    /// Fourth state which starts or continues rendering of the body in
    /// the case of a streaming equivalent where we can accept an Iterator
    /// for the stream and keep calling it as needed without going OOM because
    /// we can pause operation but use the enum state pattern simply get the next
    /// data chunk from the inner iterator on the next call to `Iterator::next()`.
    ///
    /// This is really a super useful pattern, I had a hard time thinking
    /// of what to do when you have no ability to pause a state due to
    /// say some IO that needs to occur. More nicer is this pattern will work
    /// in WebAssembly as well because its just a nitty iterator that can based on
    /// it's state decide to switch behaviour allow us to representing a streaming
    /// pattern easily because an iterator can move to the next state after calling
    /// it's `Iterator::next()` method and since until the stream is exhausted or an
    /// error is raised, we simply swap a new `Self::BodyStreaming` with the new state of
    /// the iterator securely tracked via the wrapping Arc.
    ///
    /// Once done it moves state to the `Http11ReqState::BodyStream`
    ///  or `Http11ReqState::End` variant.
    BodyStreaming(Option<BoxedSendableDataIterator<BoxedError>>),

    /// `ChunkedBodyStreaming` like `BodyStreaming` is meant to support
    /// handling of a chunked body parts where
    ///
    /// Holds the `Send` iterator straight from `SendSafeBody::ChunkedStream`,
    /// so the renderer can live inside a `Send` valtron task that writes the
    /// body incrementally on a non-blocking socket.
    ChunkedBodyStreaming(Option<BoxedSendableIterator<ChunkedData, BoxedError>>),

    /// `LineFeedStreaming` like `BodyStreaming` is meant to support
    /// handling of a chunked body parts where
    ///
    /// `Send` for the same reason as `ChunkedBodyStreaming`.
    LineFeedStreaming(Option<BoxedSendableIterator<LineFeed, BoxedError>>),

    /// The final state of the rendering which once read ends the iterator.
    End,
}

/// [`Http11RequestBodyIterator`] represents the rendering of a `HTTP`
/// request via an Iterator pattern that supports both sync and async
/// contexts.
pub struct Http11RequestBodyIterator(Option<Http11RequestBodyState>);

impl Http11RequestBodyIterator {
    #[must_use]
    pub fn new(request: SimpleIncomingRequest) -> Self {
        Self(Some(Http11RequestBodyState::Intro(Box::new(request))))
    }
}

impl Iterator for Http11RequestBodyIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    // Iterator state machine: one arm per render state makes the body long.
    #[allow(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        match self.0.take()? {
            Http11RequestBodyState::Intro(mut request) => {
                if request.body.is_none() {
                    // tell the iterator we want it to end
                    self.0 = Some(Http11RequestBodyState::End);

                    return Some(Err(Http11RenderError::InvalidSituationUsedIterator));
                }

                let body = request.body.take().unwrap();
                match body {
                    SendSafeBody::None => {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(b"".to_vec()))
                    }
                    SendSafeBody::Text(inner) => {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(inner.into_bytes()))
                    }
                    SendSafeBody::Bytes(inner) => {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(inner))
                    }
                    SendSafeBody::ChunkedStream(mut streamer_container) => {
                        if let Some(inner) = streamer_container.take() {
                            self.0 =
                                Some(Http11RequestBodyState::ChunkedBodyStreaming(Some(inner)));
                            Some(Ok(b"".to_vec()))
                        } else {
                            // tell the iterator we want it to end
                            self.0 = Some(Http11RequestBodyState::End);
                            Some(Ok(b"\r\n".to_vec()))
                        }
                    }
                    SendSafeBody::Stream(mut streamer_container) => {
                        if let Some(inner) = streamer_container.take() {
                            self.0 = Some(Http11RequestBodyState::BodyStreaming(Some(inner)));
                            Some(Ok(b"".to_vec()))
                        } else {
                            // tell the iterator we want it to end
                            self.0 = Some(Http11RequestBodyState::End);
                            Some(Ok(b"\r\n".to_vec()))
                        }
                    }
                    SendSafeBody::LineFeedStream(mut streamer_container) => {
                        if let Some(inner) = streamer_container.take() {
                            self.0 = Some(Http11RequestBodyState::LineFeedStreaming(Some(inner)));
                            Some(Ok(b"".to_vec()))
                        } else {
                            // tell the iterator we want it to end
                            self.0 = Some(Http11RequestBodyState::End);
                            Some(Ok(b"\r\n".to_vec()))
                        }
                    }
                    SendSafeBody::SseStream(mut streamer_container) => {
                        // SSE streams should not be rendered as request bodies
                        // This is a response-only body type
                        if streamer_container.take().is_some() {
                            tracing::warn!(
                                "SseStream body type is not supported for HTTP request rendering"
                            );
                        }
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(b"\r\n".to_vec()))
                    }
                }
            }
            Http11RequestBodyState::LineFeedStreaming(container) => {
                if let Some(mut body_iterator) = container {
                    if let Some(collected) = body_iterator.next() {
                        match collected {
                            Ok(inner) => {
                                self.0 = Some(Http11RequestBodyState::LineFeedStreaming(Some(
                                    body_iterator,
                                )));

                                match inner {
                                    LineFeed::Line(content) => Some(Ok(Http11Chunk::Chunked(
                                        content.into_bytes(),
                                    )
                                    .render())),
                                    LineFeed::SKIP => Some(Ok(b"".to_vec())),
                                    LineFeed::END => {
                                        self.0 = Some(Http11RequestBodyState::End);
                                        Some(Ok(b"0\r\n\r\n".to_vec()))
                                    }
                                }
                            }
                            Err(err) => {
                                self.0 = Some(Http11RequestBodyState::End);
                                Some(Err(err.into()))
                            }
                        }
                    } else {
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(b"0\r\n\r\n".to_vec()))
                    }
                } else {
                    self.0 = Some(Http11RequestBodyState::End);
                    Some(Ok(b"".to_vec()))
                }
            }
            Http11RequestBodyState::ChunkedBodyStreaming(container) => {
                if let Some(mut body_iterator) = container {
                    if let Some(collected) = body_iterator.next() {
                        match collected {
                            Ok(inner) => match inner {
                                ChunkedData::Data(bytes, ext) => {
                                    self.0 = Some(Http11RequestBodyState::ChunkedBodyStreaming(
                                        Some(body_iterator),
                                    ));
                                    let exts = ext.unwrap_or_default();
                                    Some(Ok(Http11Chunk::ChunkedExt(bytes, exts).render()))
                                }
                                ChunkedData::Trailers(_) => {
                                    self.0 = Some(Http11RequestBodyState::ChunkedBodyStreaming(
                                        Some(body_iterator),
                                    ));
                                    Some(Ok(b"".to_vec()))
                                }
                                ChunkedData::DataEnded => {
                                    self.0 = Some(Http11RequestBodyState::End);
                                    Some(Ok(b"0\r\n\r\n".to_vec()))
                                }
                            },
                            Err(err) => {
                                self.0 = Some(Http11RequestBodyState::End);
                                Some(Err(err.into()))
                            }
                        }
                    } else {
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(b"0\r\n\r\n".to_vec()))
                    }
                } else {
                    self.0 = Some(Http11RequestBodyState::End);
                    Some(Ok(b"".to_vec()))
                }
            }
            Http11RequestBodyState::BodyStreaming(container) => {
                if let Some(mut body_iterator) = container {
                    if let Some(collected) = body_iterator.next() {
                        match collected {
                            Ok(Data::Bytes(inner)) => {
                                self.0 = Some(Http11RequestBodyState::BodyStreaming(Some(
                                    body_iterator,
                                )));
                                Some(Ok(Http11Chunk::Chunked(inner).render()))
                            }
                            Ok(Data::Retry) => {
                                self.0 = Some(Http11RequestBodyState::BodyStreaming(Some(
                                    body_iterator,
                                )));
                                Some(Ok(b"".to_vec()))
                            }
                            Err(err) => {
                                self.0 = Some(Http11RequestBodyState::End);
                                Some(Err(err.into()))
                            }
                        }
                    } else {
                        // Inner exhausted — emit terminating chunk.
                        self.0 = Some(Http11RequestBodyState::End);
                        Some(Ok(b"0\r\n\r\n".to_vec()))
                    }
                } else {
                    self.0 = Some(Http11RequestBodyState::End);
                    Some(Ok(b"".to_vec()))
                }
            }

            // Ends the iterator
            Http11RequestBodyState::End => None,
        }
    }
}

/// [`Http11ReqState`] is an interesting pattern I am playing with
/// where instead of forcing async where I want chunked process instead
/// we can use rust typed state pattern where we define an enum of a singular
/// type with it's multiple iterations where each defines a possible state
/// though we loose the benefit where a state can't be returned to since
/// we would use different structs in a true typedstate pattern.
/// I am not sure what to call this maybe the switching enum option state
/// pattern.
///
/// The benefit is that now I can represent different states of the rendering
/// of a HTTP 1.1 Request object via enum's options/variants where the iterator
/// [`Http11RequestIterator`] can swap out the state and use this to decide
/// it's internal state with just use of the Iterator.
/// The idea is this pattern will work regardless of whether sync or async
/// because you can wrap the iterator in an async iterator if you want which is nice
/// as iterator are pulled based nor pushed based, you need to call `Iterator::next` to
/// get the next data anyway which in my view fits great with such a pattern.
#[allow(clippy::large_enum_variant)]
pub enum Http11ReqState {
    /// Stating variant of the rendering of a HTTP 1.1 request
    /// when this starts it renders the starting line of your request.
    /// e.g GET location:port HTTP/1.1
    ///
    /// Once done it moves state to the `Http11ReqState::Headers` variant.
    Intro(SimpleIncomingRequest),

    /// Second state which renders the headers of a request to the iterator
    /// as the next value.
    ///
    /// Once done it moves state to the `Http11ReqState::Body` variant.
    Descriptor(Box<(SimpleIncomingRequest, Http11RequestDescriptorIterator)>),

    /// Third state which starts rendering the body of the request
    /// this variant is unique because depending on the body type it can
    /// go to the End variant or the `BodyStreaming` variant.
    ///
    /// Once done it moves state to the `Http11ReqState::BodyStream`
    ///  or `Http11ReqState::End` variant.
    Body(Http11RequestBodyIterator),

    /// The final state of the rendering which once read ends the iterator.
    End,
}

/// [`Http11RequestIterator`] represents the rendering of a `HTTP`
/// request via an Iterator pattern that supports both sync and async
/// contexts.
pub struct Http11RequestIterator(Option<Http11ReqState>);

impl Http11RequestIterator {
    #[must_use]
    pub fn new(request: SimpleIncomingRequest) -> Self {
        Self(Some(Http11ReqState::Intro(request)))
    }
}

impl Iterator for Http11RequestIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0.take()? {
            Http11ReqState::Intro(request) => {
                let desc_iterator = Http11RequestDescriptorIterator::new(request.descriptor());

                // switch state to headers
                self.0 = Some(Http11ReqState::Descriptor(Box::new((
                    request,
                    desc_iterator,
                ))));

                Some(Ok(vec![]))
            }
            Http11ReqState::Descriptor(inner) => {
                let (request, mut descriptor_iterator) = *inner;
                let next = descriptor_iterator.next();
                if next.is_none() {
                    self.0 = Some(Http11ReqState::Body(Http11RequestBodyIterator::new(
                        request,
                    )));
                    return Some(Ok(vec![]));
                }

                self.0 = Some(Http11ReqState::Descriptor(Box::new((
                    request,
                    descriptor_iterator,
                ))));

                next
            }
            Http11ReqState::Body(mut request) => {
                let next = request.next();
                if next.is_none() {
                    self.0 = Some(Http11ReqState::End);
                    return Some(Ok(vec![]));
                }

                self.0 = Some(Http11ReqState::Body(request));

                next
            }

            // Ends the iterator
            Http11ReqState::End => None,
        }
    }
}

// ============================================================================
// HTTP/1.1 response part rendering (Decision 12 §1–§3, Decided Details #1)
//
// Shared byte-level renderers so the atomic whole-response iterator and the
// per-part iterators (streaming handlers) emit IDENTICAL wire bytes — the atomic
// path is a composition of the same parts.
// ============================================================================

/// Render the status line: `HTTP/1.1 <code> <reason>\r\n`.
fn render_status_line(status: &Status) -> Vec<u8> {
    format!("HTTP/1.1 {}\r\n", status.status_line()).into_bytes()
}

/// Render a header block followed by the terminating CRLF. Multi-value headers
/// join with `, ` (RFC 9110 field-combining).
fn render_header_block(headers: &SimpleHeaders) -> Vec<u8> {
    let mut encoded_headers = String::new();
    for (key, values) in headers {
        if *key == SimpleHeader::SET_COOKIE {
            for value in values {
                write!(encoded_headers, "{key}: {value}\r\n")
                    .expect("format the header into a string");
            }
        } else {
            write!(encoded_headers, "{key}: {}\r\n", values.join(", "))
                .expect("format the header into a string");
        }
    }
    encoded_headers.push_str("\r\n");
    encoded_headers.into_bytes()
}

/// Render the last-chunk marker + trailer block + final CRLF for a chunked stream.
/// With no trailers this is exactly the chunked terminator `0\r\n\r\n`.
fn render_trailers(trailers: &SimpleHeaders) -> Vec<u8> {
    let mut out = b"0\r\n".to_vec();
    for (key, value) in trailers {
        let joined_value = value.join(", ");
        out.extend_from_slice(format!("{key}: {joined_value}\r\n").as_bytes());
    }
    out.extend_from_slice(b"\r\n");
    out
}

/// One body chunk of a streaming HTTP/1.1 response.
///
/// WHY: The chunked wire framing (`{len:x}\r\n…\r\n`) lives in the part iterator,
/// not in any protocol (Decision 12 §2 / B5c#3 — protocols never hand-roll HTTP/1.1
/// wire format); a protocol only picks `Chunked` vs `Raw`.
///
/// WHAT: `Chunked` bytes get transfer-encoding framing; `Raw` bytes pass through
/// (content-length / close-delimited).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Http11Chunk {
    /// Framed with `{len:x}\r\n<data>\r\n` transfer-encoding syntax.
    Chunked(Vec<u8>),
    /// Framed with `{len:x};ext…\r\n<data>\r\n` — carries chunk-ext
    /// key=value pairs per RFC 7230 §4.1.1. Empty vec means no extensions
    /// (same wire output as `Chunked`).
    ChunkedExt(Vec<u8>, Extensions),
    /// Emitted verbatim (content-length / close-delimited passthrough).
    Raw(Vec<u8>),
}

impl Http11Chunk {
    /// Render this chunk to its wire bytes.
    #[must_use]
    pub fn render(&self) -> Vec<u8> {
        match self {
            Self::Raw(data) => data.clone(),
            Self::Chunked(data) => {
                let mut out = format!("{:x}\r\n", data.len()).into_bytes();
                out.extend_from_slice(data);
                out.extend_from_slice(b"\r\n");
                out
            }
            Self::ChunkedExt(data, exts) => {
                let mut header = format!("{:x}", data.len()).into_bytes();
                for (name, value) in exts {
                    header.push(b';');
                    header.extend_from_slice(name.as_bytes());
                    if let Some(val) = value {
                        header.push(b'=');
                        header.extend_from_slice(val.as_bytes());
                    }
                }
                header.extend_from_slice(b"\r\n");
                header.extend_from_slice(data);
                header.extend_from_slice(b"\r\n");
                header
            }
        }
    }
}

/// One-shot iterator emitting the status line part (`Http11::ResponseStatusLine`).
pub struct Http11ResponseStatusLineIterator(Option<Status>);

impl Http11ResponseStatusLineIterator {
    #[must_use]
    pub fn new(status: Status) -> Self {
        Self(Some(status))
    }
}

impl Iterator for Http11ResponseStatusLineIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.take().map(|status| Ok(render_status_line(&status)))
    }
}

/// One-shot iterator emitting the header block + terminating CRLF
/// (`Http11::ResponseHeaders`). Header-less blocks (e.g. interim 1xx) render just
/// the CRLF.
pub struct Http11ResponseHeadersIterator(Option<SimpleHeaders>);

impl Http11ResponseHeadersIterator {
    #[must_use]
    pub fn new(headers: SimpleHeaders) -> Self {
        Self(Some(headers))
    }
}

impl Iterator for Http11ResponseHeadersIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .take()
            .map(|headers| Ok(render_header_block(&headers)))
    }
}

/// Two-part iterator emitting a full response head (status line + header block)
/// from a `SimpleResponse<()>` (`Http11::ResponseHead`). Interim 1xx heads are the
/// same shape emitted more than once before the final head.
pub struct Http11ResponseHeadIterator(Option<SimpleResponse<()>>, bool);

impl Http11ResponseHeadIterator {
    #[must_use]
    pub fn new(head: SimpleResponse<()>) -> Self {
        // (head, emitted_status_line?)
        Self(Some(head), false)
    }
}

impl Iterator for Http11ResponseHeadIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        let head = self.0.as_ref()?;
        if self.1 {
            // Second call: header block, then done.
            let bytes = render_header_block(&head.1);
            self.0 = None;
            Some(Ok(bytes))
        } else {
            // First call: status line.
            self.1 = true;
            Some(Ok(render_status_line(&head.0)))
        }
    }
}

/// One-shot iterator emitting a single body chunk (`Http11::ResponseBodyChunk`).
pub struct Http11ChunkIterator(Option<Http11Chunk>);

impl Http11ChunkIterator {
    #[must_use]
    pub fn new(chunk: Http11Chunk) -> Self {
        Self(Some(chunk))
    }
}

impl Iterator for Http11ChunkIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.take().map(|chunk| Ok(chunk.render()))
    }
}

/// One-shot iterator emitting the trailers part — last-chunk marker + trailer
/// block + final CRLF (`Http11::ResponseTrailers`). With empty trailers this is
/// the bare chunked terminator `0\r\n\r\n`.
pub struct Http11TrailersIterator(Option<SimpleHeaders>);

impl Http11TrailersIterator {
    #[must_use]
    pub fn new(trailers: SimpleHeaders) -> Self {
        Self(Some(trailers))
    }
}

impl Iterator for Http11TrailersIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.take().map(|trailers| Ok(render_trailers(&trailers)))
    }
}

/// State representing the varying rendering status of a http response into
/// the final HTTP message.
pub enum Http11ResState {
    Intro(SimpleOutgoingResponse),
    Headers(SimpleOutgoingResponse),
    Body(SimpleOutgoingResponse),
    BodyStreaming(Option<BoxedSendableDataIterator<BoxedError>>),
    LineFeedStreaming(Option<LineFeedVecIterator<BoxedError>>),
    ChunkedBodyStreaming(Option<ChunkedVecIterator<BoxedError>>),
    End,
}

pub struct Http11ResponseIterator(Option<Http11ResState>);

impl Http11ResponseIterator {
    #[must_use]
    pub fn new(response: SimpleOutgoingResponse) -> Self {
        Self(Some(Http11ResState::Intro(response)))
    }
}

/// We want to implement an iterator that generates valid HTTP response
/// message like:
///
///   HTTP/1.1 200 OK
///   Date: Sun, 10 Oct 2010 23:26:07 GMT
///   Server: Apache/2.2.8 (Ubuntu) `mod_ssl/2.2.8` OpenSSL/0.9.8g
///   Last-Modified: Sun, 26 Sep 2010 22:04:35 GMT
///   `ETag`: "45b6-834-49130cc1182c0"
///   Accept-Ranges: bytes
///   Content-Length: 12
///   Connection: close
///   Content-Type: text/html
///
///   Hello world!
///
impl Iterator for Http11ResponseIterator {
    type Item = Result<Vec<u8>, Http11RenderError>;

    // Iterator state machine: one arm per render state makes the body long.
    #[allow(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        let _span = tracing::span!(tracing::Level::TRACE, "next").entered();
        match self.0.take()? {
            Http11ResState::Intro(response) => {
                // switch state to headers

                // generate HTTP 1.1 intro (shared with the ResponseStatusLine part)
                let intro = render_status_line(&response.status);

                self.0 = Some(Http11ResState::Headers(response));

                Some(Ok(intro))
            }
            Http11ResState::Headers(response) => {
                // HTTP 1.1 normally requires at least 1 header — EXCEPT for
                // informational (1xx) interim responses (e.g. `100 Continue`),
                // which are legitimately header-less: `HTTP/1.1 100 Continue\r\n\r\n`.
                // For those, emit just the terminating CRLF and proceed.
                if response.headers.is_empty() {
                    let is_informational = response.status.clone().into_usize() < 200;
                    if is_informational {
                        self.0 = Some(Http11ResState::Body(response));
                        return Some(Ok(b"\r\n".to_vec()));
                    }
                    // tell the iterator we want it to end
                    self.0 = Some(Http11ResState::End);

                    return Some(Err(Http11RenderError::HeadersRequired));
                }

                // Header block + terminating CRLF (shared with the ResponseHeaders part).
                let block = render_header_block(&response.headers);

                // switch state to body rendering next
                self.0 = Some(Http11ResState::Body(response));

                Some(Ok(block))
            }
            Http11ResState::Body(mut response) => {
                if response.body.is_none() {
                    // tell the iterator we want it to end
                    self.0 = Some(Http11ResState::End);

                    return Some(Err(Http11RenderError::InvalidSituationUsedIterator));
                }

                let body = response.body.take().unwrap();
                match body {
                    SendSafeBody::None => {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(b"".to_vec()))
                    }
                    SendSafeBody::Text(inner) => {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(inner.into_bytes()))
                    }
                    SendSafeBody::Bytes(inner) => {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(inner))
                    }
                    SendSafeBody::ChunkedStream(mut streamer_container) => {
                        if let Some(inner) = streamer_container.take() {
                            self.0 = Some(Http11ResState::ChunkedBodyStreaming(Some(inner)));
                            Some(Ok(b"".to_vec()))
                        } else {
                            // tell the iterator we want it to end
                            self.0 = Some(Http11ResState::End);
                            Some(Ok(b"".to_vec()))
                        }
                    }
                    SendSafeBody::Stream(mut streamer_container) => {
                        if let Some(inner) = streamer_container.take() {
                            self.0 = Some(Http11ResState::BodyStreaming(Some(inner)));
                            Some(Ok(b"".to_vec()))
                        } else {
                            // tell the iterator we want it to end
                            self.0 = Some(Http11ResState::End);
                            Some(Ok(b"".to_vec()))
                        }
                    }
                    SendSafeBody::LineFeedStream(mut streamer_container) => {
                        if let Some(inner) = streamer_container.take() {
                            self.0 = Some(Http11ResState::LineFeedStreaming(Some(inner)));
                            Some(Ok(b"".to_vec()))
                        } else {
                            // tell the iterator we want it to end
                            self.0 = Some(Http11ResState::End);
                            Some(Ok(b"".to_vec()))
                        }
                    }
                    SendSafeBody::SseStream(mut streamer_container) => {
                        // SSE streams should not be rendered as response bodies directly
                        // They are for consuming SSE events, not for HTTP response rendering
                        if streamer_container.take().is_some() {
                            tracing::warn!(
                                "SseStream body type is not supported for HTTP response rendering"
                            );
                        }
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(b"".to_vec()))
                    }
                }
            }
            Http11ResState::LineFeedStreaming(container) => {
                if let Some(mut body_iterator) = container {
                    if let Some(collected) = body_iterator.next() {
                        match collected {
                            Ok(inner) => {
                                self.0 =
                                    Some(Http11ResState::LineFeedStreaming(Some(body_iterator)));

                                match inner {
                                    LineFeed::Line(content) => Some(Ok(content.into_bytes())),
                                    LineFeed::SKIP => Some(Ok(b"".to_vec())),
                                    LineFeed::END => {
                                        // tell the iterator we want it to end
                                        self.0 = Some(Http11ResState::End);

                                        // return None here
                                        None
                                    }
                                }
                            }
                            Err(err) => {
                                // tell the iterator we want it to end
                                self.0 = Some(Http11ResState::End);
                                Some(Err(err.into()))
                            }
                        }
                    } else {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(b"".to_vec()))
                    }
                } else {
                    // tell the iterator we want it to end
                    self.0 = Some(Http11ResState::End);
                    Some(Ok(b"".to_vec()))
                }
            }
            Http11ResState::ChunkedBodyStreaming(mut response) => {
                if let Some(mut actual_iterator) = response.take() {
                    if let Some(collected) = actual_iterator.next() {
                        match collected {
                            Ok(inner) => match inner {
                                ChunkedData::Data(bytes, ext) => {
                                    self.0 = Some(Http11ResState::ChunkedBodyStreaming(Some(
                                        actual_iterator,
                                    )));
                                    let exts = ext.unwrap_or_default();
                                    Some(Ok(Http11Chunk::ChunkedExt(bytes, exts).render()))
                                }
                                ChunkedData::Trailers(_) => {
                                    self.0 = Some(Http11ResState::ChunkedBodyStreaming(Some(
                                        actual_iterator,
                                    )));
                                    Some(Ok(b"".to_vec()))
                                }
                                ChunkedData::DataEnded => {
                                    self.0 = Some(Http11ResState::End);
                                    Some(Ok(b"0\r\n\r\n".to_vec()))
                                }
                            },
                            Err(err) => {
                                // tell the iterator we want it to end
                                self.0 = Some(Http11ResState::End);
                                Some(Err(err.into()))
                            }
                        }
                    } else {
                        // Inner exhausted — emit the chunked terminator so the client
                        // sees a well-formed body, matching the request renderer.
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(b"0\r\n\r\n".to_vec()))
                    }
                } else {
                    // tell the iterator we want it to end
                    self.0 = Some(Http11ResState::End);
                    Some(Ok(b"".to_vec()))
                }
            }
            Http11ResState::BodyStreaming(mut response) => {
                if let Some(mut actual_iterator) = response.take() {
                    let next = actual_iterator.next();

                    if let Some(collected) = next {
                        match collected {
                            Ok(Data::Bytes(inner)) => {
                                self.0 = Some(Http11ResState::BodyStreaming(Some(actual_iterator)));

                                Some(Ok(inner))
                            }
                            Ok(Data::Retry) => {
                                // Transient retry — yield empty and continue
                                self.0 = Some(Http11ResState::BodyStreaming(Some(actual_iterator)));
                                Some(Ok(b"".to_vec()))
                            }
                            Err(err) => {
                                // tell the iterator we want it to end
                                self.0 = Some(Http11ResState::End);
                                Some(Err(err.into()))
                            }
                        }
                    } else {
                        // tell the iterator we want it to end
                        self.0 = Some(Http11ResState::End);
                        Some(Ok(b"".to_vec()))
                    }
                } else {
                    // tell the iterator we want it to end
                    self.0 = Some(Http11ResState::End);
                    Some(Ok(b"".to_vec()))
                }
            }

            // Ends the iterator
            Http11ResState::End => None,
        }
    }
}

pub enum Http11 {
    Request(SimpleIncomingRequest),
    RequestDescriptor(RequestDescriptor),
    RequestBody(SimpleIncomingRequest),
    /// Atomic whole-response — now composed from the per-part renderers below.
    Response(SimpleOutgoingResponse),

    // ── per-part variants (Decision 12 §2 / Decided Details #1) — streaming
    //    handlers compose these; a raw stream just ends, a chunked stream ends
    //    with `ResponseTrailers` (which emits `0\r\n\r\n`). ──
    /// The status line only: `HTTP/1.1 <code> <reason>\r\n`.
    ResponseStatusLine(Status),
    /// The header block + terminating CRLF.
    ResponseHeaders(SimpleHeaders),
    /// Status line + header block in one (interim 1xx = emitted more than once).
    ResponseHead(SimpleResponse<()>),
    /// One body chunk (chunked-framed or raw).
    ResponseBodyChunk(Http11Chunk),
    /// Last-chunk marker + trailer block + final CRLF.
    ResponseTrailers(SimpleHeaders),
}

impl Http11 {
    #[must_use]
    pub fn request_descriptor(req: RequestDescriptor) -> Self {
        Self::RequestDescriptor(req)
    }

    #[must_use]
    pub fn request_body(req: SimpleIncomingRequest) -> Self {
        Self::RequestBody(req)
    }

    #[must_use]
    pub fn request(req: SimpleIncomingRequest) -> Self {
        Self::Request(req)
    }

    #[must_use]
    pub fn response(res: SimpleOutgoingResponse) -> Self {
        Self::Response(res)
    }

    #[must_use]
    pub fn response_status_line(status: Status) -> Self {
        Self::ResponseStatusLine(status)
    }

    #[must_use]
    pub fn response_headers(headers: SimpleHeaders) -> Self {
        Self::ResponseHeaders(headers)
    }

    #[must_use]
    pub fn response_head(head: SimpleResponse<()>) -> Self {
        Self::ResponseHead(head)
    }

    #[must_use]
    pub fn response_body_chunk(chunk: Http11Chunk) -> Self {
        Self::ResponseBodyChunk(chunk)
    }

    #[must_use]
    pub fn response_trailers(trailers: SimpleHeaders) -> Self {
        Self::ResponseTrailers(trailers)
    }
}

impl RenderHttp for Http11 {
    type Error = Http11RenderError;

    fn http_render(
        self,
    ) -> std::result::Result<BoxedResultIterator<Vec<u8>, Self::Error>, Self::Error> {
        match self {
            Self::RequestDescriptor(request) => {
                Ok(Box::new(Http11RequestDescriptorIterator::new(request)))
            }
            Self::RequestBody(request) => Ok(Box::new(Http11RequestBodyIterator::new(request))),
            Self::Request(request) => Ok(Box::new(Http11RequestIterator::new(request))),
            Self::Response(response) => Ok(Box::new(Http11ResponseIterator::new(response))),
            Self::ResponseStatusLine(status) => {
                Ok(Box::new(Http11ResponseStatusLineIterator::new(status)))
            }
            Self::ResponseHeaders(headers) => {
                Ok(Box::new(Http11ResponseHeadersIterator::new(headers)))
            }
            Self::ResponseHead(head) => Ok(Box::new(Http11ResponseHeadIterator::new(head))),
            Self::ResponseBodyChunk(chunk) => Ok(Box::new(Http11ChunkIterator::new(chunk))),
            Self::ResponseTrailers(trailers) => Ok(Box::new(Http11TrailersIterator::new(trailers))),
        }
    }
}

pub struct SimpleResponse<T>(Status, SimpleHeaders, T, Option<ReadWakeSource>);

impl<T> core::fmt::Display for SimpleResponse<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimpleResponse")
            .field("status", &self.0)
            .field("headers", &self.1)
            .finish()
    }
}

impl<T> core::fmt::Debug for SimpleResponse<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimpleResponse")
            .field("status", &self.0)
            .field("headers", &self.1)
            .field("body", &"<omitted>")
            .finish_non_exhaustive()
    }
}

impl SimpleResponse<()> {
    #[must_use]
    pub fn no_body(status: Status, headers: SimpleHeaders) -> Self {
        Self(status, headers, (), None)
    }
}

impl<T> SimpleResponse<T> {
    pub fn new(status: Status, headers: SimpleHeaders, body: T) -> Self {
        Self(status, headers, body, None)
    }

    pub fn get_status(&self) -> Status {
        self.0.clone()
    }

    pub fn get_headers_ref(&self) -> &SimpleHeaders {
        &self.1
    }

    pub fn get_headers_mut(&mut self) -> &mut SimpleHeaders {
        &mut self.1
    }

    pub fn get_body_ref(&self) -> &T {
        &self.2
    }

    pub fn get_body_mut(&mut self) -> &mut T {
        &mut self.2
    }
}

impl<T> SimpleResponse<T> {
    pub fn into_parts(self) -> (Status, SimpleHeaders, T) {
        (self.0, self.1, self.2)
    }

    pub fn take_body(self) -> T {
        self.2
    }
}

impl SimpleResponse<SendSafeBody> {
    /// Build a response whose body already carries an optional readiness source
    /// (Feature 29). The sync `into_parts`/`take_body` still return the plain
    /// `SendSafeBody` and drop the source; async callers use
    /// [`Self::into_async_parts`] or [`Self::take_async_body`].
    #[must_use]
    pub fn with_read_wake(
        status: Status,
        headers: SimpleHeaders,
        body: SendSafeBody,
        source: Option<ReadWakeSource>,
    ) -> Self {
        Self(status, headers, body, source)
    }

    /// Consume the response and convert the body to [`AsyncSendSafeBody`] with
    /// the readiness source attached, so `poll_next` parks instead of spinning.
    #[must_use]
    pub fn into_async_parts(self) -> (Status, SimpleHeaders, AsyncSendSafeBody) {
        let Self(status, headers, body, source) = self;
        let mut async_body = AsyncSendSafeBody::from(body);
        if let Some(source) = source {
            async_body = async_body.with_read_wake(source);
        }
        (status, headers, async_body)
    }

    /// Consume the response and return only the async body with its source.
    #[must_use]
    pub fn take_async_body(self) -> AsyncSendSafeBody {
        self.into_async_parts().2
    }

    /// Consume the response and return the status, headers, body and the
    /// attached readiness source together.
    ///
    /// A caller that builds its own stream over the body (for example the
    /// Server-Sent Events path, which needs the event type) uses this instead
    /// of [`Self::into_async_parts`], which would discard the event framing.
    #[must_use]
    pub fn into_parts_with_wake(
        self,
    ) -> (Status, SimpleHeaders, SendSafeBody, Option<ReadWakeSource>) {
        let Self(status, headers, body, source) = self;
        (status, headers, body, source)
    }

    /// Return true when the response status code is in the `2xx` success range.
    #[must_use]
    pub fn is_success(&self) -> bool {
        let code = self.0.clone().into_usize();
        (200..300).contains(&code)
    }

    /// Return `Ok(self)` for a `2xx` status or an error carrying the status code.
    ///
    /// # Errors
    ///
    /// Returns [`crate::shared::client::body_reader::SimpleResponseError::HttpStatus`]
    /// when the status code is outside `200..300`.
    pub fn ensure_success(
        self,
    ) -> std::result::Result<Self, crate::shared::client::body_reader::SimpleResponseError> {
        if self.is_success() {
            Ok(self)
        } else {
            let status = self.0.clone();
            let code = status.clone().into_usize();
            Err(
                crate::shared::client::body_reader::SimpleResponseError::HttpStatus {
                    status,
                    code,
                },
            )
        }
    }

    /// Look up the first header value matching `name` (ASCII case-insensitive).
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.1.iter().find_map(|(k, vals)| {
            if k.to_string().eq_ignore_ascii_case(name) {
                vals.first().map(String::as_str)
            } else {
                None
            }
        })
    }

    /// Consume the response body asynchronously, enforcing a strict `limit` in bytes.
    ///
    /// Delegates to [`crate::shared::client::body_reader::collect_bytes_bounded_strict`].
    ///
    /// # Errors
    ///
    /// Returns [`crate::shared::client::body_reader::SimpleResponseError`] when
    /// the body exceeds `limit` or the stream fails.
    pub async fn into_bytes_bounded(
        self,
        limit: usize,
    ) -> std::result::Result<Vec<u8>, crate::shared::client::body_reader::SimpleResponseError> {
        let body = self.take_async_body();
        crate::shared::client::body_reader::collect_bytes_bounded_strict(body, limit).await
    }

    /// Consume the response body as UTF-8 text asynchronously, enforcing a strict `limit` in bytes.
    ///
    /// Delegates to [`crate::shared::client::body_reader::collect_string_bounded_strict`].
    ///
    /// # Errors
    ///
    /// Returns [`crate::shared::client::body_reader::SimpleResponseError`] when
    /// the body exceeds `limit`, fails to read, or is invalid UTF-8.
    pub async fn into_string_bounded(
        self,
        limit: usize,
    ) -> std::result::Result<String, crate::shared::client::body_reader::SimpleResponseError> {
        let body = self.take_async_body();
        crate::shared::client::body_reader::collect_string_bounded_strict(body, limit).await
    }

    /// Consume the response body as JSON asynchronously, enforcing a strict `limit` in bytes.
    ///
    /// Delegates to [`crate::shared::client::body_reader::collect_json_bounded_strict`].
    ///
    /// # Errors
    ///
    /// Returns [`crate::shared::client::body_reader::SimpleResponseError`] when
    /// the body exceeds `limit`, fails to read, or fails JSON deserialization.
    pub async fn into_json_bounded<T: serde::de::DeserializeOwned>(
        self,
        limit: usize,
    ) -> std::result::Result<T, crate::shared::client::body_reader::SimpleResponseError> {
        let body = self.take_async_body();
        crate::shared::client::body_reader::collect_json_bounded_strict(body, limit).await
    }
}

pub type Protocol = String;

/// [`HttpResponseIntro`] represents the definition properties a http response message
/// has at the start.
pub type HttpResponseIntro = (Status, Proto, Option<String>);

#[derive(Debug, PartialEq, Eq)]
pub enum IncomingResponseParts {
    SKIP,
    NoBody,
    Intro(Status, Proto, Option<String>),
    Headers(SimpleHeaders),
    SizedBody(SendSafeBody),
    StreamedBody(SendSafeBody),
}

impl core::fmt::Display for IncomingResponseParts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Intro(status, proto, text) => {
                write!(f, "Intro({status:?}, {proto:?}, {text:?})")
            }
            Self::Headers(headers) => write!(f, "Headers({headers:?})"),
            Self::SizedBody(_) => write!(f, "SizedBody(_)"),
            Self::StreamedBody(_) => write!(f, "StreamedBody(_)"),
            Self::NoBody => write!(f, "NoBody"),
            Self::SKIP => write!(f, "SKIP"),
        }
    }
}

// pub struct ResponseAsIterator<T>(Vec<Result<T, HttpReaderError>>);

// impl<T> Iterator for ResponseAsIterator<T> {
//     type Item = Result<IncomingResponseParts, HttpReaderError>;

//     fn next(&mut self) -> Option<Self::Item> {
//         self.0.next()
//     }
// }

/// [`HttpRequestIntro`] represents the definition properties a http request message
/// has at the start.
pub type HttpRequestIntro = (SimpleMethod, SimpleUrl, Proto);

#[derive(Debug, PartialEq, Eq)]
pub enum IncomingRequestParts {
    SKIP,
    NoBody,
    Intro(SimpleMethod, SimpleUrl, Proto),
    Headers(SimpleHeaders),
    SizedBody(SendSafeBody),
    StreamedBody(SendSafeBody),
}

impl core::fmt::Display for IncomingRequestParts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Intro(method, url, proto) => {
                write!(f, "Intro({method:?}, {url:?}, {proto})")
            }
            Self::Headers(headers) => write!(f, "Headers({headers:?})"),
            Self::SizedBody(_) => write!(f, "SizedBody(_)"),
            Self::StreamedBody(_) => write!(f, "StreamedBody(_)"),
            Self::NoBody => write!(f, "NoBody"),
            Self::SKIP => write!(f, "SKIP"),
        }
    }
}

pub trait BodyExtractor {
    /// extract will attempt to extract the relevant Body of a `TcpStream` shared
    /// Extract body content from a stream based on the body type.
    ///
    /// # Errors
    /// Returns `SendableBoxedError` if extraction fails due to I/O errors, size limits, or protocol violations.
    fn extract<T: Read + Send + Sync + 'static>(
        &self,
        body: Body,
        stream: SharedByteBufferStream<T>,
    ) -> Result<SendSafeBody, SendableBoxedError>;

    /// Caps on the frames a parser must buffer whole (header block, chunk-size
    /// line, line, server-sent event).
    fn frame_limits(&self) -> super::framing::FrameLimits {
        super::framing::FrameLimits::default()
    }

    /// Response decompression settings. The default does not decode, so an
    /// extractor that does not opt in keeps the wire bytes.
    fn decompression(&self) -> CompressionConfig {
        CompressionConfig::disabled()
    }

    /// The read buffer size for a decoded response body.
    fn body_batch_size(&self) -> usize {
        8192
    }
}

const CHUNKED_VALUE: &str = "chunked";
const MAX_HEADER_NAME_LEN: usize = (1 << 16) - 1;
const MAX_URI_LEN: usize = 8192; // 8KB - RFC 7231 Section 6.5.10 (414 URI Too Long)
const TEXT_STREAM_MIME_TYPE: &str = "text/event-stream";

static SPACE_CHARS: &[char] = &[' ', '\n', '\t', '\r'];
static ALLOWED_HEADER_NAME_CHARS: &[char] = &[
    '!', '#', '$', '%', '&', '\'', '*', '+', '-', '.', '^', '_', '`', '|', '~',
];

static TRANSFER_ENCODING_VALUES: &[&str] = &["chunked", "compress", "deflate", "gzip"];

static NO_SPLIT_HEADERS: &[SimpleHeader] = &[
    SimpleHeader::SET_COOKIE,
    SimpleHeader::DATE,
    SimpleHeader::ETAG,
    SimpleHeader::SERVER,
    SimpleHeader::LAST_MODIFIED,
    SimpleHeader::WWW_AUTHENTICATE,
];

#[derive(Clone)]
pub struct HeaderReader<T: std::io::Read> {
    reader: SharedByteBufferStream<T>,
    max_header_key_length: Option<usize>,
    max_header_value_length: Option<usize>,
    max_header_values_count: Option<usize>,
    max_total_header_size: Option<usize>,
}

impl<T> HeaderReader<T>
where
    T: std::io::Read,
{
    #[must_use]
    pub fn new(
        reader: SharedByteBufferStream<T>,
        max_header_key_length: Option<usize>,
        max_header_values_count: Option<usize>,
        max_header_value_length: Option<usize>,
    ) -> Self {
        Self {
            reader,
            max_header_key_length,
            max_header_value_length,
            max_header_values_count,
            max_total_header_size: Some(65536), // 64KB default
        }
    }

    #[must_use]
    pub fn with_total_header_size_limit(mut self, limit: Option<usize>) -> Self {
        self.max_total_header_size = limit;
        self
    }
}

impl<T> HeaderReader<T>
where
    T: std::io::Read,
{
    // Long by design: parses every header line plus continuation folds.
    #[allow(clippy::too_many_lines)]
    fn parse_headers(&mut self) -> Result<SimpleHeaders, HttpReaderError> {
        let _span = tracing::span!(tracing::Level::TRACE, "parse_headers").entered();
        let mut headers: SimpleHeaders = BTreeMap::new();
        let mut total_header_size: usize = 0;

        let mut line = String::new();

        // let mut borrowed_reader = match self.reader.write() {
        //     Ok(borrowed_reader) => borrowed_reader,
        //     Err(_) => return Err(HttpReaderError::GuardedResourceAccess),
        // };

        let mut last_header: Option<String> = None;

        loop {
            let line_read_result = self
                .reader
                .do_once_mut(|binding| binding.read_line(&mut line))
                // Surface a non-blocking `WouldBlock` distinctly so the caller can
                // park and retry instead of failing the whole read (F11).
                .map_err(HttpReaderError::from_read_io);

            line_read_result?;

            if line.trim().is_empty()
                && (line == "\n" || line == "\r\n" || line == "\n\n" || line.is_empty())
            {
                line.clear();
                break;
            }

            // Check total header size limit (DoS protection)
            total_header_size += line.len();
            if let Some(max_total) = self.max_total_header_size {
                if total_header_size > max_total {
                    return Err(HttpReaderError::TotalHeaderSizeTooLarge(total_header_size));
                }
            }

            if !line.contains(':') && last_header.is_none() {
                return Err(HttpReaderError::InvalidHeaderLine);
            }

            let line_parts: Vec<&str> = line.splitn(2, ':').collect();

            // if its start with an invalid character then indicate error
            if line_parts.len() == 2 && line_parts[1].starts_with('\r') {
                return Err(HttpReaderError::HeaderValueStartingWithCR);
            }

            // Breaks line folding handling
            // if line_parts[1] == "\n" || line_parts[1].trim().is_empty() {
            //     return Err(HttpReaderError::HeaderValueStartingWithLF);
            // }

            let (header_key, header_value) = if !line.contains(':') && last_header.is_some() {
                (last_header.clone().unwrap(), line.clone())
            } else {
                (line_parts[0].to_string(), line_parts[1].trim().to_string())
            };

            last_header = Some(header_key.clone());

            let max_header_key_length: usize = match self.max_header_key_length {
                Some(max_value) => max_value,
                None => MAX_HEADER_NAME_LEN,
            };

            if !header_key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ALLOWED_HEADER_NAME_CHARS.contains(&c))
            {
                return Err(HttpReaderError::HeaderKeyContainsNotAllowedChars);
            }

            if header_key.trim() == "" {
                return Err(HttpReaderError::InvalidHeaderKey);
            }

            if header_key.len() > max_header_key_length {
                return Err(HttpReaderError::HeaderKeyGreaterThanLimit(
                    MAX_HEADER_NAME_LEN,
                ));
            }

            // disallow encoded CR: "%0D"
            if header_key.contains("%0D") {
                return Err(HttpReaderError::HeaderKeyContainsEncodedCRLF);
            }

            // disallow encoded LF: "%0A"
            if header_key.contains("%0A") {
                return Err(HttpReaderError::HeaderKeyContainsEncodedCRLF);
            }

            if let Some(allowed_max_key_length) = self.max_header_key_length {
                if header_key.len() > allowed_max_key_length {
                    return Err(HttpReaderError::HeaderKeyTooLong);
                }
            }

            if let Some(allowed_max_key_length) = self.max_header_value_length {
                if header_value.len() > allowed_max_key_length {
                    return Err(HttpReaderError::HeaderKeyTooLong);
                }
            }

            if header_value.starts_with('\r') {
                return Err(HttpReaderError::HeaderValueStartingWithCR);
            }

            for space_char in SPACE_CHARS {
                if header_key.contains(*space_char) {
                    return Err(HttpReaderError::InvalidHeaderKey);
                }
            }

            if let Some(max_value) = self.max_header_value_length {
                if header_value.len() > max_value {
                    return Err(HttpReaderError::HeaderValueGreaterThanLimit(
                        MAX_HEADER_NAME_LEN,
                    ));
                }
            }

            if header_value == "," {
                return Err(HttpReaderError::InvalidHeaderValue);
            }
            if header_value.starts_with(',') {
                return Err(HttpReaderError::InvalidHeaderValueStarter);
            }
            if header_value.ends_with(" ,") {
                return Err(HttpReaderError::InvalidHeaderValueEnder);
            }

            // disallow encoded CR: "%0D"
            if header_value.contains("%0D") {
                return Err(HttpReaderError::HeaderValueContainsEncodedCRLF);
            }

            // disallow encoded LF: "%0A"
            if header_value.contains("%0A") {
                return Err(HttpReaderError::HeaderValueContainsEncodedCRLF);
            }

            // check if there is any funny business with headers
            // for header_value_part in header_value.split(','). {}

            tracing::trace!(key = %header_key, "Parsed header");
            let actual_key = SimpleHeader::from(header_key);

            if let Some(values) = headers.get_mut(&actual_key) {
                if header_value.trim() == "" {
                    line.clear();
                    continue;
                }

                if NO_SPLIT_HEADERS.iter().any(|n| n == &actual_key) {
                    values.push(header_value);
                } else {
                    values.extend(split_header_list(&actual_key, &header_value));
                }

                if let Some(allowed_max_value_count) = self.max_header_values_count {
                    if values.len() > allowed_max_value_count {
                        return Err(HttpReaderError::HeaderValuesHasTooManyItems);
                    }
                }

                line.clear();
                continue;
            }

            if header_value.trim() == "" {
                headers.insert(actual_key, vec![]);

                line.clear();
                continue;
            }

            if NO_SPLIT_HEADERS.iter().any(|n| n == &actual_key) {
                headers.insert(actual_key, vec![header_value]);
            } else {
                let header_values: Vec<String> =
                    split_header_list(&actual_key, &header_value).collect();

                if let Some(allowed_max_value_count) = self.max_header_values_count {
                    if header_values.len() > allowed_max_value_count {
                        return Err(HttpReaderError::HeaderValuesHasTooManyItems);
                    }
                }

                headers.insert(actual_key, header_values);
            }

            line.clear();
        }

        Ok(headers)
    }
}

#[derive(Clone, Debug)]
pub enum HttpReadState {
    Intro,
    Headers,
    OnlyHeaders,
    Body(Body),
    NoBody,
    Finished,
}

#[derive(Clone)]
pub struct HttpRequestReader<F: BodyExtractor, T: std::io::Read> {
    reader: SharedByteBufferStream<T>,
    state: HttpReadState,
    bodies: F,
    max_body_length: Option<usize>,
    max_header_key_length: Option<usize>,
    max_header_value_length: Option<usize>,
    max_header_values_count: Option<usize>,
}

#[derive(Clone)]
pub struct HttpSendRequestReader<F: BodyExtractor, T: std::io::Read + Send + Sync + 'static>(
    HttpRequestReader<F, T>,
);

impl<F, T> From<HttpRequestReader<F, T>> for HttpSendRequestReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    fn from(value: HttpRequestReader<F, T>) -> Self {
        Self(value)
    }
}

impl<F, T> DerefMut for HttpSendRequestReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<F, T> Deref for HttpSendRequestReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    type Target = HttpRequestReader<F, T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<F, T> Iterator for HttpSendRequestReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    type Item = Result<IncomingRequestParts, HttpReaderError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl<F, T> HttpRequestReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read,
{
    pub fn new(reader: SharedByteBufferStream<T>, bodies: F) -> Self {
        Self {
            bodies,
            max_body_length: None,
            max_header_key_length: None,
            max_header_value_length: None,
            max_header_values_count: None,
            state: HttpReadState::Intro,
            reader,
        }
    }

    pub fn from_state(
        read_state: HttpReadState,
        reader: SharedByteBufferStream<T>,
        bodies: F,
    ) -> Self {
        Self {
            bodies,
            max_body_length: None,
            max_header_key_length: None,
            max_header_value_length: None,
            max_header_values_count: None,
            state: read_state,
            reader,
        }
    }

    pub fn limited_body(
        reader: SharedByteBufferStream<T>,
        bodies: F,
        max_body_length: usize,
    ) -> Self {
        Self {
            bodies,
            max_header_key_length: None,
            max_header_value_length: None,
            max_header_values_count: None,
            max_body_length: Some(max_body_length),
            state: HttpReadState::Intro,
            reader,
        }
    }

    pub fn limited_headers(
        reader: SharedByteBufferStream<T>,
        bodies: F,
        max_header_key_length: usize,
        max_header_values_count: usize,
        max_header_value_length: usize,
    ) -> Self {
        Self {
            bodies,
            reader,
            max_body_length: None,
            max_header_key_length: Some(max_header_key_length),
            max_header_values_count: Some(max_header_values_count),
            max_header_value_length: Some(max_header_value_length),
            state: HttpReadState::Intro,
        }
    }

    pub fn limited(
        reader: SharedByteBufferStream<T>,
        bodies: F,
        max_body_length: usize,
        max_header_key_length: usize,
        max_header_values_count: usize,
        max_header_value_length: usize,
    ) -> Self {
        Self {
            bodies,
            reader,
            max_body_length: Some(max_body_length),
            max_header_key_length: Some(max_header_key_length),
            max_header_values_count: Some(max_header_values_count),
            max_header_value_length: Some(max_header_value_length),
            state: HttpReadState::Intro,
        }
    }

    /// Returns a mutable reference to the underlying stream.
    pub fn stream_mut(&mut self) -> &mut SharedByteBufferStream<T> {
        &mut self.reader
    }
}

static NO_BODY_METHODS: &[SimpleMethod] = &[SimpleMethod::HEAD, SimpleMethod::CONNECT];

impl<F, T> Iterator for HttpRequestReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    type Item = Result<IncomingRequestParts, HttpReaderError>;

    // Iterator state machine: one arm per read state makes the body long.
    #[allow(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        let _span = tracing::span!(tracing::Level::TRACE, "next").entered();
        let no_body = matches!(&self.state, HttpReadState::OnlyHeaders);

        match &self.state {
            HttpReadState::Intro => {
                let mut line = String::new();

                let line_read_result = self
                    .reader
                    .do_once_mut(|binding| binding.read_line(&mut line))
                    .map_err(|err| HttpReaderError::LineReadFailed(Box::new(err)));

                tracing::trace!(
                    "Pulling the next request data from connection: {:?}",
                    &line_read_result
                );

                match line_read_result {
                    Err(e) => {
                        tracing::trace!("Http read error: {:?}", &e);
                        self.state = HttpReadState::Finished;
                        return Some(Err(e));
                    }
                    Ok(0) => {
                        // EOF - peer closed connection
                        tracing::trace!("EOF reached, closing connection");
                        self.state = HttpReadState::Finished;
                        return None;
                    }
                    Ok(_) => {}
                }

                let intro_parts: Vec<&str> = line
                    .split_whitespace()
                    .filter(|item| !item.trim().is_empty())
                    .collect();

                if intro_parts.is_empty() {
                    self.state = HttpReadState::Intro;
                    return Some(Ok(IncomingRequestParts::SKIP));
                }

                // if the lines is more than two then this is not
                // allowed or wanted, so fail immediately.
                tracing::trace!(
                    "Http Starter with line: {:?} from {:?}",
                    &intro_parts,
                    &line
                );

                if intro_parts.len() != 2 && intro_parts.len() != 3 {
                    self.state = HttpReadState::Finished;
                    return Some(Err(HttpReaderError::InvalidLine(line.clone())));
                }

                let method = SimpleMethod::from(intro_parts[0].to_string());

                // Validate URI length (RFC 7231 Section 6.5.10 - 414 URI Too Long)
                if intro_parts[1].len() > MAX_URI_LEN {
                    self.state = HttpReadState::Finished;
                    return Some(Err(HttpReaderError::UriTooLong(intro_parts[1].len())));
                }

                // ensure to capture and skip methods that should not have a body attached.
                self.state = if NO_BODY_METHODS.iter().any(|n| n == &method) {
                    HttpReadState::OnlyHeaders
                } else {
                    HttpReadState::Headers
                };

                // this means no protocol is provided, by default use HTTP11
                if intro_parts.len() == 2 {
                    tracing::trace!("Creating intro part from 2 components: {:?}", &intro_parts);

                    return Some(Ok(IncomingRequestParts::Intro(
                        method,
                        SimpleUrl::url_with_query(intro_parts[1].to_string()),
                        Proto::HTTP11,
                    )));
                }

                match Proto::from_str(intro_parts[2]) {
                    Ok(proto) => {
                        tracing::trace!("Creating intro part for: {:?}", proto);

                        Some(Ok(IncomingRequestParts::Intro(
                            method,
                            SimpleUrl::url_with_query(intro_parts[1].to_string()),
                            proto,
                        )))
                    }
                    Err(err) => {
                        tracing::error!(
                            "Error generating proto: {:?} from {:?}",
                            err,
                            &intro_parts
                        );

                        Some(Err(HttpReaderError::ProtoBuildFailed(Box::new(err))))
                    }
                }
            }
            HttpReadState::Headers | HttpReadState::OnlyHeaders => {
                let mut header_reader = HeaderReader::new(
                    self.reader.clone(),
                    self.max_header_key_length,
                    self.max_header_values_count,
                    self.max_header_value_length,
                );

                let headers = match header_reader.parse_headers() {
                    Ok(header) => header,
                    Err(err) => {
                        self.state = HttpReadState::Finished;
                        return Some(Err(err));
                    }
                };

                if no_body {
                    self.state = HttpReadState::NoBody;
                    return Some(Ok(IncomingRequestParts::Headers(headers)));
                }

                // if header has content type that is equal to text/event-stream
                // then set state to line feed streaming body.
                if let Some(content_types) = headers.get(&SimpleHeader::CONTENT_TYPE) {
                    if content_types
                        .iter()
                        .map(|item| item.to_lowercase())
                        .filter(|item| item == TEXT_STREAM_MIME_TYPE)
                        .count()
                        != 0
                    {
                        self.state = HttpReadState::Body(Body::LineFeedBody(headers.clone()));

                        return Some(Ok(IncomingRequestParts::Headers(headers)));
                    }
                }

                // if its a chunked body then send and move state to chunked body state
                if let Some(transfer_encodings) = headers.get(&SimpleHeader::TRANSFER_ENCODING) {
                    tracing::trace!("Transfer Encoding value: {:?}", &transfer_encodings);

                    let content_length_header = headers.get(&SimpleHeader::CONTENT_LENGTH);

                    if content_length_header.is_some() {
                        return Some(Err(
                            HttpReaderError::BothTransferEncodingAndContentLengthNotAllowed,
                        ));
                    }

                    let allowed_values: HashSet<String> = TRANSFER_ENCODING_VALUES
                        .iter()
                        .map(|item| (*item).into())
                        .collect();

                    let current_values: HashSet<String> = transfer_encodings
                        .iter()
                        .map(|item| item.to_lowercase())
                        .collect();

                    let difference: HashSet<_> =
                        current_values.difference(&allowed_values).collect();

                    if !difference.is_empty() {
                        return Some(Err(HttpReaderError::UnknownTransferEncodingHeaderValue));
                    }

                    if current_values.len() == 1 && !current_values.contains(CHUNKED_VALUE) {
                        return Some(Err(HttpReaderError::UnsupportedTransferEncodingType));
                    }

                    if current_values.len() > 1 {
                        if let Some(chunked_index) = transfer_encodings
                            .iter()
                            .position(|n| n.eq_ignore_ascii_case(CHUNKED_VALUE))
                        {
                            tracing::trace!("Chunked header index: {}", chunked_index);
                            if chunked_index != (current_values.len() - 1) {
                                return Some(Err(HttpReaderError::ChunkedEncodingMustBeLast));
                            }
                        } else {
                            return Some(Err(HttpReaderError::UnknownTransferEncodingHeaderValue));
                        }
                    }

                    self.state = HttpReadState::Body(Body::ChunkedBody(
                        transfer_encodings.clone(),
                        headers.clone(),
                    ));
                    return Some(Ok(IncomingRequestParts::Headers(headers)));
                }

                // Since it does not have a TRANSFER_ENCODING header then it
                // must have a CONTENT_LENGTH
                // header.
                if let Some(content_size_headers) = headers.get(&SimpleHeader::CONTENT_LENGTH) {
                    if content_size_headers.is_empty() {
                        self.state = HttpReadState::NoBody;
                        return Some(Ok(IncomingRequestParts::Headers(headers)));
                    }

                    // Reject duplicate Content-Length
                    if content_size_headers.len() > 1 {
                        self.state = HttpReadState::Finished;
                        return Some(Err(HttpReaderError::DuplicateContentLength));
                    }

                    let content_size_str = content_size_headers.first().expect("get content size");
                    match content_size_str.parse::<u64>() {
                        Ok(value) => {
                            if let Some(max_value) = self.max_body_length {
                                if value > (max_value as u64) {
                                    return Some(Err(
                                        HttpReaderError::BodyContentSizeIsGreaterThanLimit(
                                            max_value,
                                        ),
                                    ));
                                }
                            }

                            if value == 0 {
                                self.state = HttpReadState::NoBody;
                            } else {
                                self.state =
                                    HttpReadState::Body(Body::LimitedBody(value, headers.clone()));
                            }

                            Some(Ok(IncomingRequestParts::Headers(headers)))
                        }
                        Err(err) => {
                            self.state = HttpReadState::Finished;
                            Some(Err(HttpReaderError::InvalidContentSizeValue(Box::new(err))))
                        }
                    }
                } else {
                    self.state = HttpReadState::NoBody;
                    Some(Ok(IncomingRequestParts::Headers(headers)))
                }
            }
            HttpReadState::NoBody => {
                self.state = HttpReadState::Finished;
                Some(Ok(IncomingRequestParts::NoBody))
            }
            HttpReadState::Body(body) => {
                let cloned_stream = self.reader.clone();
                match self.bodies.extract(body.clone(), cloned_stream) {
                    Ok(generated_body) => {
                        // once we've gotten a body iterator and gives it to the user
                        // the next state is finished.
                        self.state = HttpReadState::Finished;

                        match generated_body {
                            SendSafeBody::None => Some(Ok(IncomingRequestParts::NoBody)),
                            SendSafeBody::LineFeedStream(inner) => {
                                Some(Ok(IncomingRequestParts::StreamedBody(
                                    SendSafeBody::LineFeedStream(inner),
                                )))
                            }
                            SendSafeBody::Stream(inner) => Some(Ok(
                                IncomingRequestParts::StreamedBody(SendSafeBody::Stream(inner)),
                            )),
                            SendSafeBody::ChunkedStream(inner) => {
                                Some(Ok(IncomingRequestParts::StreamedBody(
                                    SendSafeBody::ChunkedStream(inner),
                                )))
                            }
                            SendSafeBody::Bytes(inner) => Some(Ok(
                                IncomingRequestParts::SizedBody(SendSafeBody::Bytes(inner)),
                            )),
                            SendSafeBody::Text(inner) => Some(Ok(IncomingRequestParts::SizedBody(
                                SendSafeBody::Text(inner),
                            ))),
                            SendSafeBody::SseStream(inner) => Some(Ok(
                                IncomingRequestParts::StreamedBody(SendSafeBody::SseStream(inner)),
                            )),
                        }
                    }
                    Err(err) => {
                        self.state = HttpReadState::Finished;
                        Some(Err(HttpReaderError::BodyBuildFailed(err)))
                    }
                }
            }
            HttpReadState::Finished => None,
        }
    }
}

#[derive(Clone)]
pub struct HttpResponseReader<F: BodyExtractor, T: std::io::Read + 'static> {
    reader: SharedByteBufferStream<T>,
    state: HttpReadState,
    bodies: F,
    max_body_length: Option<usize>,
    max_header_key_length: Option<usize>,
    max_header_value_length: Option<usize>,
    max_header_values_count: Option<usize>,
}

#[derive(Clone)]
pub struct HttpSendResponseReader<F: BodyExtractor, T: std::io::Read + Send + Sync + 'static>(
    HttpResponseReader<F, T>,
);

impl<F, T> From<HttpResponseReader<F, T>> for HttpSendResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    fn from(value: HttpResponseReader<F, T>) -> Self {
        Self(value)
    }
}

impl<F, T> HttpSendResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    /// [`branch`] will create a new `HttpSendResponseReader`
    /// with state reset which will allow you to continue reading a response from the reader.
    #[must_use]
    pub fn branch_reader(self) -> Self {
        Self(self.0.branch_reader())
    }
}

impl<F, T> Iterator for HttpSendResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    type Item = Result<IncomingResponseParts, HttpReaderError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl<F, T> DerefMut for HttpSendResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<F, T> Deref for HttpSendResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    type Target = HttpResponseReader<F, T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<F, T> HttpResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + 'static,
{
    /// [`branch`] will create a new `HttpSendResponseReader`
    /// with state reset which will allow you to continue reading a response from the reader.
    #[must_use]
    pub fn branch_reader(self) -> Self {
        Self::new(self.reader, self.bodies)
    }
}

impl<F, T> HttpResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + 'static,
{
    pub fn new(reader: SharedByteBufferStream<T>, bodies: F) -> Self {
        Self {
            bodies,
            max_body_length: None,
            max_header_key_length: None,
            max_header_value_length: None,
            max_header_values_count: None,
            state: HttpReadState::Intro,
            reader,
        }
    }

    pub fn from_state(
        read_state: HttpReadState,
        reader: SharedByteBufferStream<T>,
        bodies: F,
    ) -> Self {
        Self {
            bodies,
            max_body_length: None,
            max_header_key_length: None,
            max_header_value_length: None,
            max_header_values_count: None,
            state: read_state,
            reader,
        }
    }

    pub fn limited_body(
        reader: SharedByteBufferStream<T>,
        bodies: F,
        max_body_length: usize,
    ) -> Self {
        Self {
            bodies,
            max_header_key_length: None,
            max_header_value_length: None,
            max_header_values_count: None,
            max_body_length: Some(max_body_length),
            state: HttpReadState::Intro,
            reader,
        }
    }

    pub fn limited_headers(
        reader: SharedByteBufferStream<T>,
        bodies: F,
        max_header_key_length: usize,
        max_header_values_count: usize,
        max_header_value_length: usize,
    ) -> Self {
        Self {
            bodies,
            reader,
            max_body_length: None,
            max_header_key_length: Some(max_header_key_length),
            max_header_values_count: Some(max_header_values_count),
            max_header_value_length: Some(max_header_value_length),
            state: HttpReadState::Intro,
        }
    }

    pub fn limited(
        reader: SharedByteBufferStream<T>,
        bodies: F,
        max_body_length: usize,
        max_header_key_length: usize,
        max_header_values_count: usize,
        max_header_value_length: usize,
    ) -> Self {
        Self {
            bodies,
            reader,
            max_body_length: Some(max_body_length),
            max_header_key_length: Some(max_header_key_length),
            max_header_values_count: Some(max_header_values_count),
            max_header_value_length: Some(max_header_value_length),
            state: HttpReadState::Intro,
        }
    }

    /// Returns a mutable reference to the underlying stream.
    pub fn stream_mut(&mut self) -> &mut SharedByteBufferStream<T> {
        &mut self.reader
    }
}

impl<F, T> Iterator for HttpResponseReader<F, T>
where
    F: BodyExtractor,
    T: std::io::Read + Send + Sync + 'static,
{
    type Item = Result<IncomingResponseParts, HttpReaderError>;

    // Iterator state machine: one arm per read state makes the body long.
    #[allow(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        let _span = tracing::span!(tracing::Level::TRACE, "next").entered();
        let no_body = matches!(&self.state, HttpReadState::OnlyHeaders);
        tracing::trace!(
            "Current state of HttpResponseReader: {:?} -> should handle as no_body={}",
            std::mem::discriminant(&self.state),
            no_body
        );

        match &self.state {
            HttpReadState::Intro => {
                let mut line = String::new();

                let line_read_result = self
                    .reader
                    .do_once_mut(|binding| binding.read_line(&mut line))
                    .map_err(HttpReaderError::from_read_io);

                tracing::trace!(
                    "Response start line: {:?} -> {:?}",
                    &line,
                    &line_read_result
                );
                match line_read_result {
                    // No data yet: read_line peeked without consuming, so the
                    // stream is untouched. Keep `Intro` state and let the driving
                    // task park (`Depends`) and retry when the socket is readable.
                    Err(HttpReaderError::WouldBlock) => {
                        tracing::trace!("Intro read would block; parking for retry");
                        return Some(Err(HttpReaderError::WouldBlock));
                    }
                    Err(e) => {
                        tracing::trace!("Http read error: {:?}", &e);
                        self.state = HttpReadState::Finished;
                        return Some(Err(e));
                    }
                    Ok(0) => {
                        // EOF - peer closed connection
                        tracing::trace!("EOF reached, closing connection");
                        self.state = HttpReadState::Finished;
                        return None;
                    }
                    Ok(_) => {}
                }

                let intro_parts: Vec<&str> = line
                    .splitn(2, ' ')
                    .filter(|item| !item.trim().is_empty())
                    .collect();

                if intro_parts.is_empty() {
                    self.state = HttpReadState::Intro;
                    return Some(Ok(IncomingResponseParts::SKIP));
                }

                // if the lines is more than two then this is not
                // allowed or wanted, so fail immediately.
                tracing::trace!(
                    "Http Starter with line: {:?} from {:?}",
                    &intro_parts,
                    &line
                );

                if intro_parts.len() != 2 && intro_parts.len() != 3 {
                    self.state = HttpReadState::Finished;
                    return Some(Err(HttpReaderError::InvalidLine(line.clone())));
                }

                let status_parts: Vec<&str> = intro_parts[1]
                    .splitn(2, ' ')
                    .filter(|item| !item.trim().is_empty())
                    .collect();

                // ignore the last part, we do not care
                let status = Status::from(status_parts[0].to_string());
                tracing::trace!(
                    "Http Starter status: {:?} from {:?} (intro: {:?}",
                    &status,
                    &status_parts,
                    &intro_parts,
                );

                // ensure to capture and skip methods that should not have a body attached.
                // Per RFC 7230: 1xx, 204 No Content, and 304 Not Modified responses
                // MUST NOT include a message body.
                let no_body_status = status == Status::SwitchingProtocols
                    || status == Status::NoContent
                    || status == Status::NotModified
                    || (status.clone().into_usize() >= 100 && status.clone().into_usize() < 200);
                self.state = if no_body_status {
                    tracing::trace!(
                        "Identified a no-body status code {:?}, setting as only headers",
                        &status
                    );
                    HttpReadState::OnlyHeaders
                } else {
                    HttpReadState::Headers
                };

                // this means no protocol is provided, by default use HTTP11
                let third_line: Option<String> = if intro_parts.len() == 3 {
                    tracing::trace!("Creating intro part from 3 components: {:?}", &intro_parts);
                    Some(String::from(intro_parts[2].trim()))
                } else if status_parts.len() > 1 {
                    tracing::trace!(
                        "Creating status text part from remaining status parts: {:?}",
                        &status_parts
                    );
                    Some(String::from(status_parts[1].trim()))
                } else {
                    None
                };

                match Proto::from_str(intro_parts[0]) {
                    Ok(proto) => {
                        tracing::trace!("Creating intro part for: {:?}", proto);

                        Some(Ok(IncomingResponseParts::Intro(status, proto, third_line)))
                    }
                    Err(err) => {
                        tracing::error!(
                            "Error generating proto: {:?} from {:?}",
                            err,
                            &intro_parts
                        );

                        Some(Err(HttpReaderError::ProtoBuildFailed(Box::new(err))))
                    }
                }
            }
            HttpReadState::Headers | HttpReadState::OnlyHeaders => {
                // `HeaderReader` consumes line by line. On a non-blocking socket a
                // header block split across reads would lose the lines read before
                // the `WouldBlock`. So buffer the whole block first, without
                // consuming. Then a `WouldBlock` leaves the stream untouched and the
                // driving task can park and retry. A blocking socket fills
                // here instead of inside the parser; nothing else changes.
                let limits = self.bodies.frame_limits();
                let buffered = self.reader.do_once_mut(|buffer| {
                    super::framing::buffer_until(buffer, super::framing::header_block, &limits)
                });
                match buffered {
                    Ok(super::framing::BufferOutcome::Ready) => {}
                    Ok(super::framing::BufferOutcome::WouldBlock) => {
                        tracing::trace!("Header block incomplete; parking for retry");
                        return Some(Err(HttpReaderError::WouldBlock));
                    }
                    Err(err) => {
                        tracing::error!("Failed to buffer headers: {:?}", &err);
                        self.state = HttpReadState::Finished;
                        return Some(Err(HttpReaderError::from_read_io(err)));
                    }
                }

                let mut header_reader = HeaderReader::new(
                    self.reader.clone(),
                    self.max_header_key_length,
                    self.max_header_values_count,
                    self.max_header_value_length,
                );

                let mut headers = match header_reader.parse_headers() {
                    Ok(header) => {
                        tracing::trace!("Response headers: {:?}", RedactedHeaders(&header));
                        header
                    }
                    // No data yet on a non-blocking transport: keep `Headers` state
                    // and park. Safe to retry when the whole header block arrives in
                    // one read (the common case); a header block split across packets
                    // may consume some lines first — see F11 hardening notes.
                    Err(ref err) if err.is_would_block() => {
                        tracing::trace!("Header read would block; parking for retry");
                        return Some(Err(HttpReaderError::WouldBlock));
                    }
                    Err(err) => {
                        tracing::error!("Failed to read headers: {:?}", &err);
                        self.state = HttpReadState::Finished;
                        return Some(Err(err));
                    }
                };

                if no_body {
                    tracing::trace!("No body flag is set to true");
                    self.state = HttpReadState::NoBody;
                    return Some(Ok(IncomingResponseParts::Headers(headers)));
                }

                // Decide how the body's `Content-Encoding` is handled. The body
                // state keeps `body_headers` (the wire header) to pick the
                // decoder; the emitted copy drops the header and the now-wrong
                // `Content-Length` once the body will be decoded, so a codec
                // downstream sees plain bytes and no second decompression.
                let decompression = self.bodies.decompression();
                let decoding = super::decompression::response_decoding(&headers, &decompression);
                let body_headers = headers.clone();
                if matches!(&decoding, super::decompression::ResponseDecoding::Decode(_)) {
                    headers.remove(&SimpleHeader::CONTENT_ENCODING);
                    headers.remove(&SimpleHeader::CONTENT_LENGTH);
                }

                // if header has content type that is equal to text/event-stream
                // then set state to SSE streaming body.
                if let Some(content_types) = headers.get(&SimpleHeader::CONTENT_TYPE) {
                    tracing::trace!("Response content types: {:?}", &content_types,);
                    if content_types
                        .iter()
                        .map(|item| item.to_lowercase())
                        .filter(|item| item == TEXT_STREAM_MIME_TYPE)
                        .count()
                        != 0
                    {
                        tracing::trace!("Response uses SSE based body: {:?}", &content_types,);
                        self.state = HttpReadState::Body(Body::SseBody(body_headers.clone()));

                        return Some(Ok(IncomingResponseParts::Headers(headers)));
                    }
                }

                // if no transfer encoding and content length provided then we wont fail but
                // read the body till EOF
                if !body_headers.contains_key(&SimpleHeader::TRANSFER_ENCODING)
                    && !body_headers.contains_key(&SimpleHeader::CONTENT_LENGTH)
                {
                    tracing::trace!(
                        "Response has neither content length nor transfer_encoding: {:?}",
                        &headers,
                    );
                    self.state = HttpReadState::Body(Body::FullBody(
                        body_headers.clone(),
                        self.max_body_length,
                    ));

                    return Some(Ok(IncomingResponseParts::Headers(headers)));
                }

                // if its a chunked body then send and move state to chunked body state
                if let Some(transfer_encodings) = body_headers.get(&SimpleHeader::TRANSFER_ENCODING)
                {
                    tracing::trace!("Transfer Encoding value: {:?}", &transfer_encodings);

                    let content_length_header = body_headers.get(&SimpleHeader::CONTENT_LENGTH);

                    if content_length_header.is_some() {
                        return Some(Err(
                            HttpReaderError::BothTransferEncodingAndContentLengthNotAllowed,
                        ));
                    }

                    let allowed_values: HashSet<String> = TRANSFER_ENCODING_VALUES
                        .iter()
                        .map(|item| (*item).into())
                        .collect();

                    let current_values: HashSet<String> = transfer_encodings
                        .iter()
                        .map(|item| item.to_lowercase())
                        .collect();

                    let difference: HashSet<_> =
                        current_values.difference(&allowed_values).collect();

                    if !difference.is_empty() {
                        return Some(Err(HttpReaderError::UnknownTransferEncodingHeaderValue));
                    }

                    if current_values.len() == 1 && !current_values.contains(CHUNKED_VALUE) {
                        return Some(Err(HttpReaderError::UnsupportedTransferEncodingType));
                    }

                    if current_values.len() > 1 {
                        if let Some(chunked_index) = transfer_encodings
                            .iter()
                            .position(|n| n.eq_ignore_ascii_case(CHUNKED_VALUE))
                        {
                            tracing::trace!("Chunked header index: {}", chunked_index);
                            if chunked_index != (current_values.len() - 1) {
                                return Some(Err(HttpReaderError::ChunkedEncodingMustBeLast));
                            }
                        } else {
                            return Some(Err(HttpReaderError::UnknownTransferEncodingHeaderValue));
                        }
                    }

                    self.state = HttpReadState::Body(Body::ChunkedBody(
                        transfer_encodings.clone(),
                        body_headers.clone(),
                    ));
                    return Some(Ok(IncomingResponseParts::Headers(headers)));
                }

                // Since it does not have a TRANSFER_ENCODING header then it
                // must have a CONTENT_LENGTH
                // header.
                if let Some(content_size_headers) = body_headers.get(&SimpleHeader::CONTENT_LENGTH)
                {
                    tracing::trace!("Response content length: {:?}", &content_size_headers);

                    if content_size_headers.is_empty() {
                        self.state = HttpReadState::NoBody;
                        return Some(Ok(IncomingResponseParts::Headers(headers)));
                    }

                    // Reject duplicate Content-Length
                    if content_size_headers.len() > 1 {
                        self.state = HttpReadState::Finished;
                        return Some(Err(HttpReaderError::DuplicateContentLength));
                    }

                    let content_size_str = content_size_headers.first().expect("get content size");
                    match content_size_str.parse::<u64>() {
                        Ok(value) => {
                            if let Some(max_value) = self.max_body_length {
                                if value > (max_value as u64) {
                                    return Some(Err(
                                        HttpReaderError::BodyContentSizeIsGreaterThanLimit(
                                            max_value,
                                        ),
                                    ));
                                }
                            }

                            if value == 0 {
                                self.state = HttpReadState::NoBody;
                            } else {
                                self.state = HttpReadState::Body(Body::LimitedBody(
                                    value,
                                    body_headers.clone(),
                                ));
                            }

                            Some(Ok(IncomingResponseParts::Headers(headers)))
                        }
                        Err(err) => {
                            self.state = HttpReadState::Finished;
                            Some(Err(HttpReaderError::InvalidContentSizeValue(Box::new(err))))
                        }
                    }
                } else {
                    tracing::trace!("Response has no body: {:?}", RedactedHeaders(&headers));
                    self.state = HttpReadState::NoBody;
                    Some(Ok(IncomingResponseParts::Headers(headers)))
                }
            }
            HttpReadState::NoBody => {
                tracing::trace!("No body for response, finishing response reader");
                self.state = HttpReadState::Finished;
                Some(Ok(IncomingResponseParts::NoBody))
            }
            HttpReadState::Body(body) => {
                // The `Body` variant keeps the wire headers, so the decoder
                // sees the `Content-Encoding` that the emitted headers no
                // longer carry.
                let decompression = self.bodies.decompression();
                let decoding = super::decompression::response_decoding(
                    super::decompression::body_headers(body),
                    &decompression,
                );
                let cloned_stream = self.reader.clone();
                let extracted =
                    self.bodies
                        .extract(body.clone(), cloned_stream)
                        .and_then(|generated| {
                            super::decompression::decode_body(
                                generated,
                                decoding,
                                &decompression,
                                self.bodies.body_batch_size(),
                            )
                        });
                match extracted {
                    Ok(generated_body) => {
                        // once we've gotten a body iterator and gives it to the user
                        // the next state is finished.
                        self.state = HttpReadState::Finished;

                        match generated_body {
                            SendSafeBody::None => Some(Ok(IncomingResponseParts::NoBody)),
                            SendSafeBody::Stream(inner) => Some(Ok(
                                IncomingResponseParts::StreamedBody(SendSafeBody::Stream(inner)),
                            )),
                            SendSafeBody::LineFeedStream(inner) => {
                                Some(Ok(IncomingResponseParts::StreamedBody(
                                    SendSafeBody::LineFeedStream(inner),
                                )))
                            }
                            SendSafeBody::ChunkedStream(inner) => {
                                Some(Ok(IncomingResponseParts::StreamedBody(
                                    SendSafeBody::ChunkedStream(inner),
                                )))
                            }
                            SendSafeBody::Bytes(inner) => Some(Ok(
                                IncomingResponseParts::SizedBody(SendSafeBody::Bytes(inner)),
                            )),
                            SendSafeBody::Text(inner) => Some(Ok(
                                IncomingResponseParts::SizedBody(SendSafeBody::Text(inner)),
                            )),
                            SendSafeBody::SseStream(inner) => Some(Ok(
                                IncomingResponseParts::StreamedBody(SendSafeBody::SseStream(inner)),
                            )),
                        }
                    }
                    Err(err) => {
                        self.state = HttpReadState::Finished;
                        Some(Err(HttpReaderError::BodyBuildFailed(err)))
                    }
                }
            }
            HttpReadState::Finished => None,
        }
    }
}

pub type Line = String;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LineFeed {
    Line(Line),
    SKIP,
    END,
}

impl LineFeed {
    /// Parses line feeds from a byte string.
    ///
    /// # Errors
    /// Returns an error if parsing the line feeds fails.
    pub fn stream_line_feeds_from_string(chunk_text: &[u8]) -> Result<Self, LineFeedError> {
        let cursor = Cursor::new(chunk_text.to_vec());
        let reader = SharedByteBufferStream::rwrite(cursor);
        Self::stream_line_feeds(&reader)
    }

    /// Parses line feeds from a stream pointer.
    ///
    /// # Errors
    ///
    /// Returns a [`LineFeedError`] if parsing fails.
    pub fn stream_line_feeds<T: Read>(
        pointer: &SharedByteBufferStream<T>,
    ) -> Result<Self, LineFeedError> {
        while pointer.do_once_mut(|binding| {
            if let Ok(b) = binding.nextby2(1) {
                match b {
                    b"\r" => {
                        // if 3 forward peeks reveal additional CLRF, two or three newlines
                        // then we've gotten to end of trailer, simply just end it there without
                        // moving back.

                        if foundation_core::is_ok!(binding.peekby2(3), b"\n\r\n", b"\n\n\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }
                        if foundation_core::is_ok!(binding.peekby2(3), b"\n\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }
                        // if even with 3 bytes forward peeks, if its still only more newline, then
                        // consider this has end of chunk and move back by 1.
                        if foundation_core::is_ok!(binding.peekby2(3), b"\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }

                        // NOTE: We only want to capture one line at a time
                        if foundation_core::is_ok!(binding.peekby2(1), b"\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }

                        return true;
                    }
                    b"\n" => {
                        // if 3 forward peeks reveal additional CLRF, two or three newlines
                        // then we've gotten to end of trailer, simply just end it there without
                        // moving back.
                        if foundation_core::is_ok!(binding.peekby2(3), b"\r\n", b"\n\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }
                        if foundation_core::is_ok!(binding.peekby2(3), b"\n\n\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }
                        // if even with 3 bytes forward peeks, if its still only more newline, then
                        // consider this has end of chunk and move back by 1.
                        if foundation_core::is_ok!(binding.peekby2(3), b"\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }

                        // NOTE: We only want to capture one line at a time
                        if foundation_core::is_ok!(binding.peekby2(1), b"\n") {
                            let _ = binding.unforward_by(1);
                            return false;
                        }
                        return true;
                    }
                    _ => return true,
                }
            }
            false
        }) {}

        let line_feed_result = match pointer
            .do_once_mut(foundation_core::io::ioutils::ByteBufferPointer::consume_some)
        {
            Some(value) => match String::from_utf8(value) {
                Ok(converted_string) => Ok(if converted_string.trim().is_empty() {
                    Self::SKIP
                } else {
                    tracing::trace!("Processing::LineFeed::Line: {:?} ", &converted_string);

                    // We could process here but maybe instead process else where:
                    // let trailers: Vec<(String, Option<String>)> = converted_string
                    //     .split("\r\n")
                    //     .filter(|item| !item.trim().is_empty())
                    //     .collect();

                    Self::Line(converted_string)
                }),
                Err(err) => return Err(LineFeedError::InvalidUTF(err)),
            },
            None => Ok(Self::END),
        };

        // eat all the space
        Self::eat_space(pointer);

        // eat all newlines
        Self::eat_newlines(pointer);

        // eat all crlf
        Self::eat_crlf(pointer);

        // eat all crlf
        Self::eat_escaped_crlf(pointer);

        line_feed_result
    }

    fn eat_newlines_pointer<T: Read>(acc: &mut ByteBufferPointer<T>) {
        let newline = b"\n";
        while let Ok(b) = acc.nextby2(1) {
            if b[0] == newline[0] {
                continue;
            }

            // move backwards
            let _ = acc.unforward();
            acc.skip();

            return;
        }
    }

    fn eat_escaped_crlf_pointer<T: Read>(acc: &mut ByteBufferPointer<T>) {
        while let Ok(b) = acc.nextby2(2) {
            if b != b"\\r" && b != b"\\n" {
                // `nextby2(2)` is short when fewer than two bytes remain (a
                // truncated tail). Move back by what it actually read, or
                // `unforward_by(2)` subtracts below zero and panics.
                let read = b.len();
                let _ = acc.unforward_by(read);
                acc.skip();
                break;
            }
        }
    }

    fn eat_crlf_pointer<T: Read>(acc: &mut ByteBufferPointer<T>) {
        while let Ok(b) = acc.nextby2(1) {
            if b[0] != b'\r' && b[0] != b'\n' {
                let _ = acc.unforward();
                acc.skip();
                break;
            }
        }
    }

    fn eat_space_pointer<T: Read>(acc: &mut ByteBufferPointer<T>) {
        while let Ok(b) = acc.nextby2(1) {
            if b[0] == b' ' {
                continue;
            }

            // move backwards
            let _ = acc.unforward();
            acc.skip();
            return;
        }
    }

    fn eat_newlines<T: Read>(pointer: &SharedByteBufferStream<T>) {
        pointer.do_once_mut(|binding| Self::eat_newlines_pointer(binding));
    }

    fn eat_escaped_crlf<T: Read>(pointer: &SharedByteBufferStream<T>) {
        pointer.do_once_mut(|binding| Self::eat_escaped_crlf_pointer(binding));
    }

    fn eat_crlf<T: Read>(pointer: &SharedByteBufferStream<T>) {
        pointer.do_once_mut(|binding| Self::eat_crlf_pointer(binding));
    }

    fn eat_space<T: Read>(pointer: &SharedByteBufferStream<T>) {
        pointer.do_once_mut(|binding| Self::eat_space_pointer(binding));
    }
}

pub type ChunkSize = u64;
pub type ChunkSizeOctet = String;

// ChunkState provides a series of parsing functions that help process the Chunked Transfer Coding
// specification for Http 1.1.
//
// See https://datatracker.ietf.org/doc/html/rfc7230#[cfg(all(feature = "ssl-rustls", not(feature="ssl-openssl"), not(feature="ssl-native-tls"))))]ection-4.1:
//
//  4.1.  Chunked Transfer Coding
//
//   The chunked transfer coding wraps the payload body in order to
//    transfer it as a series of chunks, each with its own size indicator,
//    followed by an OPTIONAL trailer containing header fields.  Chunked
//    enables content streams of unknown size to be transferred as a
//    sequence of length-delimited buffers, which enables the sender to
//    retain connection persistence and the recipient to know when it has
//    received the entire message.
//
//      chunked-body   = *chunk
//                       last-chunk
//                       trailer-part
//                       CRLF
//
//      chunk          = chunk-size [ chunk-ext ] CRLF
//                       chunk-data CRLF
//      chunk-size     = 1*HEXDIG
//      last-chunk     = 1*("0") [ chunk-ext ] CRLF
//
//      chunk-data     = 1*OCTET ; a sequence of chunk-size octets
//
//    The chunk-size field is a string of hex digits indicating the size of
//    the chunk-data in octets.  The chunked transfer coding is complete
//    when a chunk with a chunk-size of zero is received, possibly followed
//    by a trailer, and finally terminated by an empty line.
//
//    A recipient MUST be able to parse and decode the chunked transfer
//    coding.
//
// 4.1.1.  Chunk Extensions
//
//    The chunked encoding allows each chunk to include zero or more chunk
//    extensions, immediately following the chunk-size, for the sake of
//    supplying per-chunk metadata (such as a signature or hash),
//    mid-message control information, or randomization of message body
//    size.
//
//      chunk-ext      = *( ";" chunk-ext-name [ "=" chunk-ext-val ] )
//
//      chunk-ext-name = token
//      chunk-ext-val  = token / quoted-string
//
//    The chunked encoding is specific to each connection and is likely to
//    be removed or recoded by each recipient (including intermediaries)
//    before any higher-level application would have a chance to inspect
//    the extensions.  Hence, use of chunk extensions is generally limited
//
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChunkState {
    Chunk(ChunkSize, ChunkSizeOctet, Option<Extensions>),
    LastChunk,
    Trailer(String),
}

impl ChunkState {
    #[must_use]
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    ///
    /// # Panics
    ///
    /// This function does not panic.
    pub fn new(chunk_size_octet: String, chunk_extension: Option<Extensions>) -> Self {
        Self::try_new(chunk_size_octet, chunk_extension).expect("should parse octet string")
    }

    /// Creates a chunk from a size octet string and optional extensions.
    ///
    /// # Errors
    ///
    /// Returns a [`ChunkStateError`] if the size octet string is not valid.
    pub fn try_new(
        chunk_size_octet: String,
        chunk_extension: Option<Extensions>,
    ) -> Result<Self, ChunkStateError> {
        match Self::parse_chunk_octet(chunk_size_octet.as_bytes()) {
            Ok(size) => Ok(Self::Chunk(size, chunk_size_octet, chunk_extension)),
            Err(err) => Err(err),
        }
    }

    /// Parses an HTTP trailer chunk from bytes.
    ///
    /// # Errors
    /// Returns an error if parsing the trailer chunk fails.
    pub fn parse_http_trailer_chunk(chunk_text: &[u8]) -> Result<Option<Self>, ChunkStateError> {
        let cursor = Cursor::new(chunk_text.to_vec());
        let reader = SharedByteBufferStream::ref_cell(cursor);
        Self::parse_http_trailer_from_pointer(&reader)
    }

    /// Parses an HTTP chunk from bytes.
    ///
    /// # Errors
    /// Returns an error if parsing the chunk fails.
    pub fn parse_http_chunk(chunk_text: &[u8]) -> Result<Self, ChunkStateError> {
        let cursor = Cursor::new(chunk_text.to_vec());
        let reader = SharedByteBufferStream::ref_cell(cursor);
        Self::parse_http_chunk_from_pointer(&reader)
    }

    /// Gets the length of an HTTP chunk header from bytes.
    ///
    /// # Errors
    /// Returns an error if getting the header length fails.
    pub fn get_http_chunk_header_length(chunk_text: &[u8]) -> Result<usize, ChunkStateError> {
        let cursor = Cursor::new(chunk_text.to_vec());
        let reader = SharedByteBufferStream::ref_cell(cursor);
        Self::get_http_chunk_header_length_from_pointer(&reader)
    }

    /// Parses an HTTP trailer chunk from a stream pointer.
    ///
    /// # Errors
    ///
    /// Returns a [`ChunkStateError`] if parsing fails.
    pub fn parse_http_trailer_from_pointer<T: Read>(
        pointer: &SharedByteBufferStream<T>,
    ) -> Result<Option<Self>, ChunkStateError> {
        // let mut acc = pointer.write().map_err(|_| ChunkStateError::ReadErrors)?;

        // eat all the space
        Self::eat_space(pointer);

        while pointer.do_once_mut(|acc| {
            if let Ok(b) = acc.nextby2(1) {
                match b {
                    b"\r" => {
                        // if 3 forward peeks reveal additional CLRF, two or three newlines
                        // then we've gotten to end of trailer, simply just end it there without
                        // moving back.
                        if foundation_core::is_ok!(acc.peekby2(3), b"\n\r\n", b"\n\n\n") {
                            let _ = acc.unforward_by(1);
                            return false;
                        }
                        if foundation_core::is_ok!(acc.peekby2(3), b"\n\n") {
                            let _ = acc.unforward_by(1);
                            return false;
                        }
                        // if even with 3 bytes forward peeks, if its still only more newline, then
                        // consider this has end of chunk and move back by 1.
                        if foundation_core::is_ok!(acc.peekby2(3), b"\n") {
                            let _ = acc.unforward_by(1);
                            return false;
                        }

                        // NOTE: We do not do this hear because we want to capture the whole trailer
                        // regardless of parts and then chunk up later.
                        //
                        // if foundation_core::is_ok!(acc.peekby2(1), b"\n") {
                        //     let _ = acc.unforward_by(1);
                        //     break;
                        // }

                        return true;
                    }
                    b"\n" => {
                        // if 3 forward peeks reveal additional CLRF, two or three newlines
                        // then we've gotten to end of trailer, simply just end it there without
                        // moving back.
                        if foundation_core::is_ok!(acc.peekby2(3), b"\r\n", b"\n\n") {
                            let _ = acc.unforward_by(1);
                            return false;
                        }
                        if foundation_core::is_ok!(acc.peekby2(3), b"\n\n\n") {
                            let _ = acc.unforward_by(1);
                            return false;
                        }
                        // if even with 3 bytes forward peeks, if its still only more newline, then
                        // consider this has end of chunk and move back by 1.
                        if foundation_core::is_ok!(acc.peekby2(3), b"\n") {
                            let _ = acc.unforward_by(1);
                            return false;
                        }

                        // NOTE: We do not do this hear because we want to capture the whole trailer
                        // regardless of parts and then chunk up later.
                        //
                        // if foundation_core::is_ok!(acc.peekby2(1), b"\n") {
                        //     let _ = acc.unforward_by(1);
                        //     break;
                        // }
                        return true;
                    }
                    _ => return true,
                }
            }

            false
        }) {}

        match pointer.do_once_mut(foundation_core::io::ioutils::ByteBufferPointer::consume) {
            Ok(value) => match String::from_utf8(value) {
                Ok(converted_string) => Ok(
                    if converted_string.is_empty() || converted_string.trim().is_empty() {
                        None
                    } else {
                        Some(Self::Trailer(converted_string))
                    },
                ),
                Err(err) => Err(ChunkStateError::InvalidOctetBytes(err)),
            },
            Err(_) => Ok(None),
        }
    }

    /// `get_http_chunk_header_length_with_pointer` lets you count the amount of bytes of chunked transfer
    /// body chunk just right till the last CRLF before the actual data it refers to.
    /// This allows you easily know how far to read out from a stream reader so you know how much
    /// data to skip to get to the actual data of the chunk.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    pub fn get_http_chunk_header_length_from_pointer<T: Read>(
        pointer: &SharedByteBufferStream<T>,
    ) -> Result<usize, ChunkStateError> {
        // let mut acc = pointer.write().map_err(|_| ChunkStateError::ReadErrors)?;
        let mut total_bytes = 0;

        // are we starting out with a CRLF, if so, count and skip it
        let _: Result<(), ChunkStateError> = pointer.do_once_mut(|acc| {
            if acc.nextby2(2)? != b"\r\n" {
                acc.skip();

                total_bytes += 2;
            }
            Ok(())
        });

        // fetch chunk_size_octet
        while pointer.do_once_mut(|acc| {
            if let Ok(content) = acc.nextby2(1) {
                match content {
                    // incase they use newline instead, http spec not respected
                    b"\r" | b"\n" => {
                        let _ = acc.unforward();
                        return false;
                    }
                    _ => {
                        total_bytes += 1;
                        return true;
                    }
                }
            }
            false
        }) {}

        // NOTE: Some chunk encoding use \r\n and others \n\n for
        // chunk encoding to have newline instead both \r\n?
        // for now allowing this to work since nodejs handles it ok.
        //
        // if data_pointer.peek(2) != Some(b"\r\n") {
        //     return Err(ChunkStateError::InvalidChunkEndingExpectedCRLF);
        // }

        pointer.do_once_mut(|acc| {
            if acc.peekby2(1)? == b"\r" {
                // once we hit a CRLF then it means we have no extensions,
                // so we return just the size and its string representation.
                if acc.peekby2(2)? != b"\r\n" {
                    return Err(ChunkStateError::InvalidChunkEndingExpectedCRLF);
                }

                _ = acc.nextby(2);
                total_bytes += 1;
            }

            // is it just a newline here, then lets manage the madness
            if acc.peekby2(1)? == b"\n" {
                _ = acc.nextby2(1)?;
                total_bytes += 1;
            }

            // once we hit a CRLF then it means we have no extensions,
            // so we return just the size and its string representation.
            if acc.peekby2(1)? == b"\r" || acc.peekby2(1)? == b" " || acc.peekby2(1)? == b"\n" {
                return Err(ChunkStateError::InvalidChunkEndingExpectedCRLF);
            }

            acc.skip();

            Ok(total_bytes)
        })
    }

    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    pub fn parse_http_chunk_from_pointer<T: Read>(
        pointer: &SharedByteBufferStream<T>,
    ) -> Result<Self, ChunkStateError> {
        // let mut acc = pointer.write()?;

        // eat up any space (except CRLF)
        Self::eat_space(pointer);

        // are we starting out with a CRLF, if so, skip it
        let _: Result<(), ChunkStateError> = pointer.do_once_mut(|acc| {
            if acc.peekby2(2)? == b"\r\n" {
                acc.nextby2(2)?;
                acc.skip();
            }

            if acc.peekby2(2)? == b"\n\n" {
                acc.nextby2(2)?;
                acc.skip();
            }

            if acc.peekby2(1)? == b"\n" {
                acc.nextby(1)?;
                acc.skip();
            }

            Ok(())
        });

        // fetch chunk_size_octet
        let mut chunk_size_octet: Option<Vec<u8>> = pointer.do_once_mut(|acc| {
            let mut chunk_size_octet: Option<Vec<u8>> = None;
            while let Ok(content) = acc.nextby2(1) {
                let b = content[0];
                match b {
                    b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F' => {}
                    b' ' | b'\r' | b'\n' | b';' => {
                        let _ = acc.unforward();
                        chunk_size_octet = Some(acc.consume()?);
                        break;
                    }
                    _ => {
                        return Err(ChunkStateError::InvalidOctetSizeByte(b));
                    }
                }
            }

            Ok(chunk_size_octet)
        })?;

        if chunk_size_octet.is_none() {
            return Err(ChunkStateError::ChunkSizeNotFound);
        }

        let (chunk_size, chunk_string): (u64, String) = match chunk_size_octet.take() {
            Some(value) => {
                let converted = Self::parse_chunk_octet(&value)?;
                match String::from_utf8(value) {
                    Ok(converted_string) => (converted, converted_string),
                    Err(err) => return Err(ChunkStateError::InvalidOctetBytes(err)),
                }
            }
            None => return Err(ChunkStateError::ChunkSizeNotFound),
        };

        // No cap on the chunk size itself: `SimpleHttpChunkIterator` streams a
        // chunk's data in `batch_size` pieces, so its size never decides how
        // much is held in memory, and `max_body_size` bounds the whole body.

        tracing::trace!(
            "Reading chunk size: {:?} to {:?}",
            &chunk_size,
            &chunk_string
        );

        // LastChunk detection MUST come first — after the chunk size is read,
        // Docker (and other servers) may close the socket. Any attempt to eat
        // CRLF/newlines will spin on WouldBlock from a dead Unix socket.
        // We still eat_space/eat_crlf/eat_newlines for non-zero chunks.
        if chunk_size == 0 {
            return Ok(Self::LastChunk);
        }

        Self::eat_space(pointer);

        // do w have the extension starter marker (a semicolon)
        let extensions: Extensions = pointer.do_once_mut(|acc| {
            let mut extensions: Extensions = Vec::new();
            if foundation_core::is_ok!(acc.peekby2(1), b";") {
                while let Ok(value) = acc.peekby2(1) {
                    if value == b"\r" || value == b"\n" {
                        break;
                    }

                    match Self::parse_http_chunk_extension(acc) {
                        Ok(extension) => extensions.push(extension),
                        Err(err) => return Err(err),
                    }
                }
            }

            Ok(extensions)
        })?;

        tracing::trace!("Extensions : {:?}", &extensions);

        // Consume **exactly one** line terminator between the chunk header and
        // its data — `chunk-size [ chunk-ext ] CRLF chunk-data CRLF` (RFC 7230
        // §4.1). A bare LF is also accepted, since some servers (the GCP
        // Discovery API among them) frame chunks LF-only.
        //
        // This used to `eat_crlf`/`eat_newlines` here, both of which loop until a
        // non-CR/LF byte. That ate the terminator *and* any CR/LF the chunk data
        // itself started with, after which `read_exact(size)` ran one or more
        // bytes late and pulled the framing delimiter in as content — so a chunk
        // carrying "\rstart" came back as "start\r". Binary payloads (Docker log
        // frames, tar, gzip) hit this constantly.
        pointer.do_once_mut(|acc| {
            if foundation_core::is_ok!(acc.peekby2(2), b"\r\n") {
                let _ = acc.nextby2(2);
                acc.skip();
            } else if foundation_core::is_ok!(acc.peekby2(1), b"\n") {
                let _ = acc.nextby2(1);
                acc.skip();
            }

            if extensions.is_empty() {
                return Ok(Self::Chunk(chunk_size, chunk_string, None));
            }

            Ok(Self::Chunk(chunk_size, chunk_string, Some(extensions)))
        })
    }

    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    // Long by design: parses a chunk extension token plus optional value.
    #[allow(clippy::too_many_lines)]
    pub fn parse_http_chunk_extension<T: Read>(
        acc: &mut ByteBufferPointer<T>,
    ) -> Result<(String, Option<String>), ChunkStateError> {
        // skip first extension starter
        if foundation_core::is_ok!(acc.peekby2(1), b";") {
            acc.nextby2(1)?;
            acc.skip();
        }

        while let Ok(b) = acc.nextby2(1) {
            match b {
                b"=" | b";" | b"\r" | b"\n" => {
                    let _ = acc.unforward();
                    break;
                }
                _ => {}
            }
        }

        let extension_key = acc.consume_some();

        // if we see a semicolon, this means this a
        // an extension without a value, stop and return as is
        if foundation_core::is_ok!(acc.peekby2(1), b";") {
            acc.nextby2(1)?;
            acc.skip();

            if let Some(ext) = extension_key {
                return match String::from_utf8(ext) {
                    Ok(converted_string) => Ok((converted_string, None)),
                    Err(err) => Err(ChunkStateError::InvalidOctetBytes(err)),
                };
            }
        }

        if foundation_core::is_ok!(acc.peekby2(1), b"\n") {
            if let Some(ext) = extension_key {
                return match String::from_utf8(ext) {
                    Ok(converted_string) => Ok((converted_string, None)),
                    Err(err) => Err(ChunkStateError::InvalidOctetBytes(err)),
                };
            }
        }

        // eat all the space
        Self::eat_space_pointer(acc);

        // skip first extension starter
        if !foundation_core::is_ok!(acc.nextby2(1), b"=") {
            if let Some(ext) = extension_key {
                return match String::from_utf8(ext) {
                    Ok(converted_string) => Ok((converted_string, None)),
                    Err(err) => Err(ChunkStateError::InvalidOctetBytes(err)),
                };
            }
            return Err(ChunkStateError::ChunkSizeNotFound);
        }

        // eat the "=" (equal sign)
        acc.skip();

        // eat all the space
        Self::eat_space_pointer(acc);

        let is_quoted = foundation_core::is_ok!(acc.peekby2(1), b"\"");

        // move pointer forward for quoted value
        let mut quoted = 0;
        if is_quoted {
            let _ = acc.forward();

            quoted += 1;
        }

        while let Ok(b) = acc.nextby2(1) {
            if is_quoted {
                match b {
                    b"\"" => {
                        // if the next one is not a semiconlon then increase
                        // quote count as this can be a embedded token.
                        if !foundation_core::is_ok!(acc.peekby2(1), b";", b"\r", b"\n") {
                            quoted += 1;
                            continue;
                        }

                        // if we see another quote and we just one then break here
                        // should be the end of the extension;
                        if quoted == 1 {
                            break;
                        }

                        quoted -= 1;
                        continue;
                    }
                    _ => continue,
                }
            }

            match b {
                b";" | b"\r" | b"\n" => {
                    let _ = acc.unforward();
                    break;
                }
                _ => {}
            }
        }

        let extension_value = acc.consume_some();

        if is_quoted {
            let _ = acc.forward();
            acc.skip();
        }

        if foundation_core::is_ok!(acc.peekby2(1), b";") {
            acc.nextby2(1)?;
            acc.skip();
        }

        match (extension_key, extension_value) {
            (Some(key), Some(value)) => match (String::from_utf8(key), String::from_utf8(value)) {
                (Ok(key_string), Ok(value_string)) => Ok((key_string, Some(value_string))),
                (Ok(_), Err(err)) | (Err(err), Ok(_) | Err(_)) => {
                    Err(ChunkStateError::InvalidOctetBytes(err))
                }
            },
            (Some(key), None) => match String::from_utf8(key) {
                Ok(converted_string) => Ok((converted_string, None)),
                Err(err) => Err(ChunkStateError::InvalidOctetBytes(err)),
            },
            (None, Some(_)) => Err(ChunkStateError::ExtensionWithNoValue),
            (None, None) => Err(ChunkStateError::ParseFailed),
        }
    }

    fn eat_space_pointer<T: Read>(acc: &mut ByteBufferPointer<T>) {
        while let Ok(b) = acc.nextby2(1) {
            if b[0] == b' ' {
                continue;
            }

            // move backwards
            let _ = acc.unforward();
            acc.skip();
            return;
        }
    }

    fn eat_space<T: Read>(pointer: &SharedByteBufferStream<T>) {
        pointer.do_once_mut(|binding| Self::eat_space_pointer(binding));
    }

    /// Parse a buffer of bytes that should contain a hex string of the size of chunk.
    ///
    /// This is taking from the [httpparse](ttps://github.com/seanmonstar/httparse) crate.
    ///
    /// It uses math trics by using the positional int value of a byte from the characters in
    /// a hexadecimal (octet) number.
    ///
    /// For each byte we review, the underlying algothmn is as follows:
    ///
    /// 1. If its a 0-9 unicode byte, for each iteration, we take the previous size (default: 0)
    ///    then take the position of the first hex code `0` then we use the formula:
    ///    => size = (size * 16) + (`b::int` - `byte(0)::int`)
    ///    We then do the above formula for every number we see.
    /// 2. If its a alphabet (a-f) or (A-F), we also take the previous size (default: 0)
    ///    then take the position of the first hex code `0` then we use the formula:
    ///
    ///    => size = ((size * 16) + 10) + (`b::int` - byte('a')`::int`)
    ///
    ///    OR
    ///
    ///    => size = ((size * 16) + 10) + (`b::int` - byte('A')`::int`)
    ///
    /// This formulas ensure we can correctly map our hexadecimal octet string into
    /// the relevant value in numbers.
    ///
    /// # Errors
    /// Returns an error if the chunk size octet contains invalid hexadecimal characters.
    pub fn parse_chunk_octet(chunk_size_octet: &[u8]) -> Result<u64, ChunkStateError> {
        const RADIX: u64 = 16;
        let mut size: u64 = 0;

        let mut data_pointer = ubytes::BytesPointer::new(chunk_size_octet);
        while let Some(content) = data_pointer.peek_next() {
            let b = content[0];
            match b {
                b'0'..=b'9' => {
                    size *= RADIX;
                    size += u64::from(b - b'0');
                }
                b'a'..=b'f' => {
                    size *= RADIX;
                    size += u64::from(b + 10 - b'a');
                }
                b'A'..=b'F' => {
                    size *= RADIX;
                    size += u64::from(b + 10 - b'A');
                }
                _ => return Err(ChunkStateError::InvalidByte(b)),
            }
        }

        Ok(size)
    }
}

pub struct SimpleLineFeedIterator<T: std::io::Read + Send + Sync>(
    SimpleHeaders,
    SharedByteBufferStream<T>,
    super::framing::FrameLimits,
);

impl<T: std::io::Read + Send + Sync> Clone for SimpleLineFeedIterator<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), self.1.clone(), self.2)
    }
}

impl<T: std::io::Read + Send + Sync> SimpleLineFeedIterator<T> {
    /// A line iterator capped by [`SimpleHttpBody::default`]'s frame limits;
    /// [`Self::with_limits`] replaces them.
    #[must_use]
    pub fn new(headers: SimpleHeaders, stream: SharedByteBufferStream<T>) -> Self {
        Self(headers, stream, SimpleHttpBody::default().4)
    }

    /// Cap each line at `limits.max_line`.
    #[must_use]
    pub fn with_limits(mut self, limits: super::framing::FrameLimits) -> Self {
        self.2 = limits;
        self
    }
}

impl<T: std::io::Read + Send + Sync> Iterator for SimpleLineFeedIterator<T> {
    type Item = Result<LineFeed, BoxedError>;

    fn next(&mut self) -> Option<Self::Item> {
        // Buffer the whole (capped) line before the parser consumes any of it:
        // a `WouldBlock` cannot split it, and a line that never ends errors at
        // `max_line` instead of growing the buffer without bound.
        let limits = self.2;
        match self.1.do_once_mut(|reader| {
            super::framing::buffer_until(reader, super::framing::line, &limits)
        }) {
            Ok(super::framing::BufferOutcome::Ready) => {}
            Ok(super::framing::BufferOutcome::WouldBlock) => {
                return Some(Err(Box::new(HttpReaderError::WouldBlock)));
            }
            Err(err) => return Some(Err(Box::new(HttpReaderError::from_read_io(err)))),
        }
        match LineFeed::stream_line_feeds(&self.1) {
            Ok(line) => {
                tracing::trace!("LineFeed::next_line: {:?}", &line);
                match &line {
                    LineFeed::END => None,
                    _ => Some(Ok(line)),
                }
            }
            Err(err) => Some(Err(Box::new(err))),
        }
    }
}

/// Iterator for SSE (Server-Sent Events) streams.
///
/// WHY: SSE bodies need to be parsed as events, not just raw bytes or lines.
/// WHAT: Wraps an `SseParser` to yield `ParseResult` items from an SSE stream.
pub struct SimpleSseIterator<T: std::io::Read + Send + Sync>(
    SimpleHeaders,
    crate::event_source::shared::SseParser<T>,
    super::framing::FrameLimits,
    SseByteCap,
);

/// The whole-body byte cap of one SSE iterator (issue #1348).
///
/// WHY: the cap must not come from an extra buffered `Read` layer. That layer
/// asks its inner stream for a full buffer, so the inner `read_size` reads one
/// reset too far and drops the error because data is available. The next read
/// then looks like a clean end of stream, and the reconnecting task never
/// retries (issues #1252 and #1413).
///
/// WHAT: counts the bytes the parser consumes and fails once they pass the
/// cap. The event itself is buffered by `buffer_until`, so memory stays bounded
/// by `max_sse_event` plus one read batch.
struct SseByteCap {
    limit: Option<u64>,
    consumed: u64,
}

impl SseByteCap {
    const fn new(limit: Option<u64>) -> Self {
        Self { limit, consumed: 0 }
    }

    /// Add the bytes of one parsed event and fail when the total passes the cap.
    fn charge(&mut self, bytes: u64) -> Result<(), SendableBoxedError> {
        self.consumed = self.consumed.saturating_add(bytes);
        let Some(limit) = self.limit else {
            return Ok(());
        };
        if self.consumed > limit {
            let limit = usize::try_from(limit).unwrap_or(usize::MAX);
            return Err(Box::new(
                HttpReaderError::BodyContentSizeIsGreaterThanLimit(limit),
            ));
        }
        Ok(())
    }
}

/// A `Read` view over a chunked body iterator that strips the chunk framing.
///
/// WHY: the reference Server-Sent Events (SSE) server sends its response with
/// `Transfer-Encoding: chunked`. The SSE parser reads plain bytes, so it must
/// see the de-chunked body, not the chunk-size lines.
pub struct ChunkedBodyReader<T: std::io::Read + Send + Sync> {
    inner: SimpleHttpChunkIterator<T>,
    pending: Vec<u8>,
    cursor: usize,
    done: bool,
}

impl<T: std::io::Read + Send + Sync> ChunkedBodyReader<T> {
    fn new(
        transfer_encoding: Vec<String>,
        headers: SimpleHeaders,
        stream: SharedByteBufferStream<T>,
        piece_size: usize,
        limits: super::framing::FrameLimits,
    ) -> Self {
        let inner = SimpleHttpChunkIterator::new(transfer_encoding, headers, stream)
            .with_limits(piece_size, limits);
        Self {
            inner,
            pending: Vec::new(),
            cursor: 0,
            done: false,
        }
    }
}

impl<T: std::io::Read + Send + Sync> std::io::Read for ChunkedBodyReader<T> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        loop {
            if self.cursor < self.pending.len() {
                let rest = &self.pending[self.cursor..];
                let n = rest.len().min(buf.len());
                buf[..n].copy_from_slice(&rest[..n]);
                self.cursor += n;
                return Ok(n);
            }
            if self.done {
                return Ok(0);
            }
            match self.inner.next() {
                Some(Ok(ChunkedData::Data(bytes, _))) => {
                    self.pending = bytes;
                    self.cursor = 0;
                }
                Some(Ok(ChunkedData::Trailers(_) | ChunkedData::DataEnded)) | None => {
                    self.done = true;
                    return Ok(0);
                }
                Some(Err(err)) if is_would_block(&*err) => {
                    return Err(std::io::Error::from(std::io::ErrorKind::WouldBlock));
                }
                Some(Err(err)) => {
                    return Err(std::io::Error::other(err.to_string()));
                }
            }
        }
    }
}

impl<T: std::io::Read + Send + Sync> Clone for SimpleSseIterator<T> {
    fn clone(&self) -> Self {
        // SseParser cannot be cloned, so we create a new one with the same stream
        // This is a limitation - SSE streams cannot be truly cloned
        Self(
            self.0.clone(),
            self.1.clone_stream(),
            self.2,
            SseByteCap {
                limit: self.3.limit,
                consumed: self.3.consumed,
            },
        )
    }
}

impl<T: std::io::Read + Send + Sync> SimpleSseIterator<T> {
    /// Create a new SSE iterator from headers and a stream.
    #[must_use]
    pub fn new(headers: SimpleHeaders, stream: SharedByteBufferStream<T>) -> Self {
        let parser = crate::event_source::shared::SseParser::new(stream);
        Self(
            headers,
            parser,
            SimpleHttpBody::default().4,
            SseByteCap::new(None),
        )
    }

    /// Cap each event at `limits.max_sse_event`.
    #[must_use]
    pub fn with_limits(mut self, limits: super::framing::FrameLimits) -> Self {
        self.2 = limits;
        self
    }

    /// Cap the whole body at `limit` bytes, counted as the parser consumes it.
    #[must_use]
    fn with_byte_cap(mut self, limit: Option<u64>) -> Self {
        self.3 = SseByteCap::new(limit);
        self
    }
}

impl<T: std::io::Read + Send + Sync> Iterator for SimpleSseIterator<T> {
    type Item = Result<crate::event_source::ParseResult, SendableBoxedError>;

    fn next(&mut self) -> Option<Self::Item> {
        // Buffer the whole (capped) event before the parser reads its lines: a
        // `WouldBlock` cannot split it, and an event that never ends errors at
        // `max_sse_event` instead of growing the buffer without bound.
        let limits = self.2;
        match self.1.stream().do_once_mut(|reader| {
            super::framing::buffer_until(reader, super::framing::sse_event, &limits)
        }) {
            Ok(super::framing::BufferOutcome::Ready) => {}
            Ok(super::framing::BufferOutcome::WouldBlock) => {
                return Some(Err(
                    Box::new(HttpReaderError::WouldBlock) as SendableBoxedError
                ));
            }
            Err(err) => {
                return Some(Err(
                    Box::new(HttpReaderError::from_read_io(err)) as SendableBoxedError
                ));
            }
        }
        // The bytes the event occupies are the unconsumed bytes before the
        // parse minus the unconsumed bytes after it. Count them so the
        // whole-body cap needs no extra buffered layer (issues #1252, #1413).
        let buffered_before = self.1.stream().do_ref(ByteBufferPointer::remaining);
        let parsed = self.1.parse_next();
        let buffered_after = self.1.stream().do_ref(ByteBufferPointer::remaining);
        let consumed = buffered_before.saturating_sub(buffered_after);
        match parsed {
            Ok(Some(result)) => {
                if let Err(error) = self.3.charge(u64::try_from(consumed).unwrap_or(u64::MAX)) {
                    return Some(Err(error));
                }
                tracing::trace!("SseIterator::next: got event");
                Some(Ok(result))
            }
            Ok(None) => {
                tracing::trace!("SseIterator::next: end of stream");
                None
            }
            Err(err) => {
                tracing::error!("SseIterator::next: error: {:?}", err);
                Some(Err(Box::new(err) as SendableBoxedError))
            }
        }
    }
}

/// Progress through the chunk currently being streamed.
#[derive(Debug, Default)]
struct ChunkProgress {
    /// The iterator consumed the complete trailer section.
    trailers_read: bool,
    /// Data bytes of the current chunk not yet handed out.
    remaining: u64,
    /// The current chunk's extensions, attached to its first piece.
    extensions: Option<Extensions>,
}

/// Iterates a chunked body, handing out chunk data in pieces of at most the
/// body extractor's `batch_size` as they arrive.
///
/// WHY: each chunk used to be read whole (up to 16 MiB), so a server sending
/// large chunks made the client hold that much per connection, and on a
/// non-blocking socket the old gate waited for the whole chunk before parsing.
/// Only the chunk-size line (and the trailer section after the last chunk) is
/// now buffered, each capped by [`super::framing::FrameLimits`]; the data
/// streams, so a chunk of any size costs at most one piece of memory.
///
/// On a non-blocking socket, a step that would block yields
/// `Err(HttpReaderError::WouldBlock)` with nothing consumed, so the driving task
/// parks and calls `next` again. A blocking socket never sees it.
pub struct SimpleHttpChunkIterator<T: std::io::Read + Send + Sync> {
    transfer_encoding: Vec<String>,
    headers: SimpleHeaders,
    stream: SharedByteBufferStream<T>,
    ended: Arc<AtomicBool>,
    progress: Arc<std::sync::Mutex<ChunkProgress>>,
    /// Most chunk-data bytes handed out at once.
    piece_size: usize,
    limits: super::framing::FrameLimits,
}

impl<T: std::io::Read + Send + Sync> Clone for SimpleHttpChunkIterator<T> {
    fn clone(&self) -> Self {
        Self {
            transfer_encoding: self.transfer_encoding.clone(),
            headers: self.headers.clone(),
            stream: self.stream.clone(),
            ended: self.ended.clone(),
            progress: self.progress.clone(),
            piece_size: self.piece_size,
            limits: self.limits,
        }
    }
}

impl<T: std::io::Read + Send + Sync> SimpleHttpChunkIterator<T> {
    /// A chunk iterator using [`SimpleHttpBody::default`]'s `batch_size` and
    /// frame limits. [`Self::with_limits`] replaces both.
    #[must_use]
    pub fn new(
        transfer_encoding: Vec<String>,
        headers: SimpleHeaders,
        stream: SharedByteBufferStream<T>,
    ) -> Self {
        let defaults = SimpleHttpBody::default();
        Self {
            transfer_encoding,
            headers,
            stream,
            ended: Arc::new(AtomicBool::new(false)),
            progress: Arc::new(std::sync::Mutex::new(ChunkProgress::default())),
            piece_size: defaults.2,
            limits: defaults.4,
        }
    }

    /// Hand out chunk data in pieces of at most `piece_size` bytes, and cap
    /// chunk-size lines and trailers with `limits`.
    #[must_use]
    pub fn with_limits(mut self, piece_size: usize, limits: super::framing::FrameLimits) -> Self {
        self.piece_size = piece_size.max(1);
        self.limits = limits;
        self
    }

    fn would_block() -> Result<ChunkedData, BoxedError> {
        Err(Box::new(HttpReaderError::WouldBlock))
    }

    /// Hand out the next piece of the current chunk's data: `piece_size`
    /// bytes, or the rest of the chunk if that is less. A chunk no larger than
    /// `piece_size` therefore arrives whole, as one item.
    fn next_piece(&self, progress: &mut ChunkProgress) -> Result<ChunkedData, BoxedError> {
        let remaining = progress.remaining;
        let piece_size = self.piece_size;
        #[allow(clippy::cast_possible_truncation)]
        let want = piece_size.min(remaining.min(usize::MAX as u64) as usize);
        let piece = self.stream.do_once_mut(|reader| {
            while reader.remaining() < want {
                match reader.fill_up() {
                    Ok(0) => {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            format!("connection closed with {remaining} bytes of the chunk unread"),
                        ));
                    }
                    Ok(_) => {}
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => return Ok(None),
                    Err(err) => return Err(err),
                }
            }
            let take = want;
            // `peek_pos == pos` between parses, so this takes exactly `take`
            // buffered bytes without touching the socket.
            let _ = reader.forward_by(take);
            reader.consume().map(Some)
        });
        match piece {
            Ok(Some(bytes)) => {
                progress.remaining -= bytes.len() as u64;
                tracing::trace!(
                    "ChunkState::Chunk::Piece: len={} remaining={}",
                    bytes.len(),
                    progress.remaining
                );
                // Chunk data is opaque octets, returned untouched. (It used to
                // have every CR stripped, which corrupted binary bodies; see
                // specifications/11-foundation-deployment/features/
                // 05-gcp-cloud-run-cli-provider/CR_BYTE_INVESTIGATION.md.)
                Ok(ChunkedData::Data(bytes, progress.extensions.take()))
            }
            Ok(None) => Self::would_block(),
            Err(err) => Err(Box::new(err)),
        }
    }
}

impl<T: std::io::Read + Send + Sync> Iterator for SimpleHttpChunkIterator<T> {
    type Item = Result<ChunkedData, BoxedError>;

    fn next(&mut self) -> Option<Self::Item> {
        let _span = tracing::span!(tracing::Level::TRACE, "next").entered();
        let ending_indicator = self.ended.clone();

        if ending_indicator.load(Ordering::Acquire) {
            let mut progress = self
                .progress
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if progress.trailers_read {
                return None;
            }
            progress.trailers_read = true;
            // Framing has buffered the last size line and all trailer lines.
            // Consume their terminators before the connection returns to the pool.
            return self.stream.do_once_mut(|reader| {
                let mut line = String::new();
                if let Err(error) = reader.read_line(&mut line) {
                    return Some(Err(Box::new(error) as BoxedError));
                }
                let mut trailers = Vec::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => break,
                        Ok(_) => {}
                        // The framing layer buffers the whole section before it
                        // sets the end flag. No buffered line means the peer sent
                        // nothing more, so treat it as the end of the section.
                        Err(error) if is_would_block(&error) => break,
                        Err(error) => return Some(Err(Box::new(error) as BoxedError)),
                    }
                    let line = line.trim_end_matches(['\r', '\n']);
                    if line.is_empty() {
                        // A blank line between trailer fields is a stray
                        // separator only when a complete trailer field follows
                        // it. Any other line, such as the next response's status
                        // line, ends the section (issue #2066). Look at the
                        // buffered bytes so the following line stays unconsumed.
                        let rest = &reader.full_scan()[reader.data_cursor()..];
                        let next_is_field = rest
                            .iter()
                            .position(|byte| *byte == b'\n')
                            .is_some_and(|line_end| rest[..line_end].contains(&b':'));
                        if !next_is_field {
                            break;
                        }
                        continue;
                    }
                    let field = match line.split_once(':') {
                        Some((key, value)) => (key.to_string(), Some(value.trim().to_string())),
                        None => (line.to_string(), None),
                    };
                    trailers.push(field);
                }
                (!trailers.is_empty()).then_some(Ok(ChunkedData::Trailers(trailers)))
            });
        }

        let progress_handle = self.progress.clone();
        let Ok(mut progress) = progress_handle.lock() else {
            return Some(Err(Box::new(HttpReaderError::GuardedResourceAccess)));
        };

        // Inside a chunk: stream its next piece.
        if progress.remaining > 0 {
            return Some(self.next_piece(&mut progress));
        }

        // Between chunks: buffer the whole (capped) size line before parsing, so
        // a `WouldBlock` cannot split it and an endless line cannot grow the
        // buffer without bound.
        let limits = self.limits;
        match self.stream.do_once_mut(|reader| {
            super::framing::buffer_until(reader, super::framing::chunk_header, &limits)
        }) {
            Ok(super::framing::BufferOutcome::Ready) => {}
            Ok(super::framing::BufferOutcome::WouldBlock) => return Some(Self::would_block()),
            Err(err) => {
                return Some(Err(Box::new(HttpReaderError::from_read_io(err))));
            }
        }

        tracing::trace!("ChunKState::StillParsingChunks");
        match ChunkState::parse_http_chunk_from_pointer(&self.stream) {
            Ok(chunk) => match chunk {
                ChunkState::Chunk(size, _, opt_exts) => {
                    tracing::trace!("ChunkState::Chunk::GetSize: {:?}", size);
                    progress.remaining = size;
                    progress.extensions = opt_exts;
                    Some(self.next_piece(&mut progress))
                }
                ChunkState::LastChunk => {
                    ending_indicator.store(true, Ordering::Release);

                    tracing::trace!("Received last Chunk, ending");
                    Some(Ok(ChunkedData::DataEnded))
                }
                ChunkState::Trailer(_) => {
                    tracing::error!("Trailer should not be recieved");
                    Some(Err(Box::new(HttpReaderError::TrailerShouldNotOccurHere)))
                }
            },
            Err(err) => Some(Err(Box::new(err))),
        }
    }
}

/// WHY: The old unit struct used `read_exact()` for `LimitedBody`, which converts
/// `WouldBlock`/`TimedOut` into `UnexpectedEof` — hiding transient TCP failures.
/// Configurable thresholds let callers control memory vs streaming trade-offs.
///
/// WHAT: HTTP body extractor with configurable size thresholds and reader settings.
///
/// HOW: For `LimitedBody`, bodies at or below `full_body_threshold` are read
/// entirely via [`FullBodyReader`] (returned as `SendSafeBody::Bytes`); larger
/// bodies are streamed via [`BatchStreamReader`] (returned as `SendSafeBody::Stream`).
/// Bodies exceeding `max_body_size` are rejected.
///
/// - First field (`max_body_size`): maximum allowed body size (applies to all body types), or `None` for no limit.
/// - Second field (`full_body_threshold`): size threshold for buffered vs streamed reads.
/// - Third field (`batch_size`): read buffer size for `BatchReader` (default: 8192).
/// - Fourth field (`max_retries`): max consecutive retries for WouldBlock/TimedOut (default: 100).
/// - Fifth field (`frame_limits`): caps on the frames a parser must see whole —
///   header block, chunk-size line, line, server-sent event. See
///   [`super::framing::FrameLimits`].
/// - Sixth field (`decompression`): response `Content-Encoding` handling and
///   the decoded-body cap. See [`CompressionConfig`].
///
/// `batch_size` is also the largest piece of chunk data handed out at once, so
/// every body kind streams in the same-sized pulls.
pub struct SimpleHttpBody(
    pub Option<u64>,
    pub u64,
    pub usize,
    pub usize,
    pub super::framing::FrameLimits,
    pub CompressionConfig,
);

impl Default for SimpleHttpBody {
    fn default() -> Self {
        // max_body_size: 1 GB, full_body_threshold: 512 KB, batch_size: 8192, max_retries: 100
        Self(
            Some(1024 * 1024 * 1024),
            512 * 1024,
            8192,
            100,
            super::framing::FrameLimits::default(),
            CompressionConfig::default(),
        )
    }
}

impl SimpleHttpBody {
    /// Creates a new `SimpleHttpBody` with explicit configuration.
    ///
    /// WHY: Callers need to configure body reading behavior (size limits, thresholds,
    /// retry behavior) for different use cases (e.g., client vs server).
    ///
    /// # Arguments
    ///
    /// * `max_body_size` - Maximum allowed body size (None = no limit)
    /// * `full_body_threshold` - Size threshold for buffered vs streamed reads
    /// * `batch_size` - Read buffer size for streaming reads
    /// * `max_retries` - Maximum consecutive retries for WouldBlock/TimedOut errors
    #[must_use]
    pub fn new(
        max_body_size: Option<u64>,
        full_body_threshold: u64,
        batch_size: usize,
        max_retries: usize,
    ) -> Self {
        Self(
            max_body_size,
            full_body_threshold,
            batch_size,
            max_retries,
            super::framing::FrameLimits::default(),
            CompressionConfig::default(),
        )
    }

    /// Replace the frame caps (header block, chunk-size line, line, event).
    #[must_use]
    pub fn with_frame_limits(mut self, limits: super::framing::FrameLimits) -> Self {
        self.4 = limits;
        self
    }

    /// Replace the whole-body byte cap; `None` removes it.
    ///
    /// The cap applies to every body kind, including a server-sent event
    /// stream. A `None` value keeps a long-lived stream unbounded.
    #[must_use]
    pub fn with_max_body_size(mut self, max_body_size: Option<u64>) -> Self {
        self.0 = max_body_size;
        self
    }

    /// Replace the response decompression settings.
    #[must_use]
    pub fn with_decompression(mut self, decompression: CompressionConfig) -> Self {
        self.5 = decompression;
        self
    }
}

impl SimpleHttpBody {
    fn extract_full<T: std::io::Read + Send + Sync + 'static>(
        &self,
        headers: &SimpleHeaders,
        optional_max_body_size: Option<BodySizeLimit>,
        stream: SharedByteBufferStream<T>,
    ) -> SendSafeBody {
        tracing::trace!(
            "FullBody: streaming body with potential max body size: {:?}, headers={:?}",
            &optional_max_body_size,
            RedactedHeaders(headers)
        );

        #[allow(clippy::cast_possible_truncation)]
        let effective_max_size = optional_max_body_size.or(self.0.map(|s| s as usize));

        let batch = BatchReader::new(stream)
            .batch_size(self.2)
            .eof_on_zero_read(true)
            .max_consecutive_retries(self.3);

        let stream: BoxedSendableDataIterator<BoxedError> = if let Some(max) = effective_max_size {
            Box::new(LimitedEOFStreamReader::new(batch, max))
        } else {
            Box::new(EOFStreamReader::new(batch))
        };

        SendSafeBody::Stream(Some(stream))
    }

    /// Extract an SSE body, applying `max_body_size` when one is configured.
    ///
    /// The transport stream passes straight to the parser, capped or not. A
    /// counting `Read` layer would absorb a reset that arrives with the last
    /// data bytes (issues #1252 and #1413), so the cap is counted by the
    /// iterator instead.
    fn extract_sse<T: std::io::Read + Send + Sync + 'static>(
        &self,
        headers: SimpleHeaders,
        stream: SharedByteBufferStream<T>,
    ) -> Result<SendSafeBody, SendableBoxedError> {
        self.extract_sse_body(headers, stream, self.0)
    }

    fn extract_sse_body<S: std::io::Read + Send + Sync + 'static>(
        &self,
        headers: SimpleHeaders,
        stream: SharedByteBufferStream<S>,
        byte_cap: Option<u64>,
    ) -> Result<SendSafeBody, SendableBoxedError> {
        tracing::trace!(
            "SseBody: returning SSE body iterator with headers={:?}",
            RedactedHeaders(&headers)
        );
        // A response with a Content-Length ends after that many bytes, even
        // when the server keeps the connection open for the next request.
        // Reading to EOF would wait for the read timeout on every such
        // response, and block the worker thread that does it. The length is the
        // compressed length: it bounds the wire bytes, before the decoder.
        let framed_len = if headers.contains_key(&SimpleHeader::TRANSFER_ENCODING) {
            None
        } else {
            headers
                .get(&SimpleHeader::CONTENT_LENGTH)
                .and_then(|values| values.first())
                .and_then(|value| value.trim().parse::<u64>().ok())
        };
        // A chunked SSE response (the reference server sends one) must be
        // de-chunked before the event parser sees it. Otherwise the parser
        // reads the chunk-size lines as event fields.
        let chunked = headers
            .get(&SimpleHeader::TRANSFER_ENCODING)
            .is_some_and(|values| {
                values
                    .iter()
                    .any(|value| value.eq_ignore_ascii_case("chunked"))
            });
        // Transfer decoding first, then content decoding, then the event parser.
        // The parser must read plain bytes: decoding after it would decode
        // parsed event lines, not the body (issue #1220).
        //
        // A body with no content coding keeps the pre-#1220 reader chain: no
        // extra buffered layer between the transport and the parser. That
        // layer made the inner `SharedByteBufferStream::read` fill its whole
        // buffer, so it absorbed an error that arrived with the last data
        // bytes; the next read then looked like a clean end of stream. A
        // reset must stay an error, or the reconnecting task never retries
        // (issue #1252). A clean end after the body's framing still ends the
        // parser normally, with or without the decoder.
        let decoding = super::decompression::response_decoding(&headers, &self.5);
        let mut parser_headers = headers.clone();
        if matches!(&decoding, super::decompression::ResponseDecoding::Decode(_)) {
            parser_headers.remove(&SimpleHeader::CONTENT_ENCODING);
        }
        let sse_iterator: BoxedSendableIterator<
            crate::event_source::ParseResult,
            SendableBoxedError,
        > = match decoding {
            super::decompression::ResponseDecoding::Unsupported(name) => {
                return Err(Box::new(HttpReaderError::UnsupportedContentEncoding(name)));
            }
            super::decompression::ResponseDecoding::None => {
                if chunked {
                    let transfer_encoding = headers
                        .get(&SimpleHeader::TRANSFER_ENCODING)
                        .cloned()
                        .unwrap_or_default();
                    let reader =
                        ChunkedBodyReader::new(transfer_encoding, headers, stream, self.2, self.4);
                    let buffered = SharedByteBufferStream::rwrite(reader);
                    Box::new(
                        SimpleSseIterator::new(parser_headers, buffered)
                            .with_limits(self.4)
                            .with_byte_cap(byte_cap),
                    )
                } else {
                    match framed_len {
                        Some(len) => {
                            let bounded =
                                SharedByteBufferStream::rwrite(std::io::Read::take(stream, len));
                            Box::new(
                                SimpleSseIterator::new(parser_headers, bounded)
                                    .with_limits(self.4)
                                    .with_byte_cap(byte_cap),
                            )
                        }
                        None => Box::new(
                            SimpleSseIterator::new(parser_headers, stream)
                                .with_limits(self.4)
                                .with_byte_cap(byte_cap),
                        ),
                    }
                }
            }
            decoding @ super::decompression::ResponseDecoding::Decode(_) => {
                let de_framed: Box<dyn std::io::Read + Send + Sync> = if chunked {
                    let transfer_encoding = headers
                        .get(&SimpleHeader::TRANSFER_ENCODING)
                        .cloned()
                        .unwrap_or_default();
                    Box::new(ChunkedBodyReader::new(
                        transfer_encoding,
                        headers,
                        stream,
                        self.2,
                        self.4,
                    ))
                } else {
                    match framed_len {
                        Some(len) => Box::new(std::io::Read::take(stream, len)),
                        None => Box::new(stream),
                    }
                };
                let decoded = super::decompression::decoding_stream(de_framed, &decoding, &self.5)?;
                let buffered = SharedByteBufferStream::rwrite(decoded);
                Box::new(
                    SimpleSseIterator::new(parser_headers, buffered)
                        .with_limits(self.4)
                        .with_byte_cap(byte_cap),
                )
            }
        };
        Ok(SendSafeBody::SseStream(Some(sse_iterator)))
    }
}

impl BodyExtractor for SimpleHttpBody {
    fn frame_limits(&self) -> super::framing::FrameLimits {
        self.4
    }

    fn decompression(&self) -> CompressionConfig {
        self.5.clone()
    }

    fn body_batch_size(&self) -> usize {
        self.2
    }

    fn extract<T: std::io::Read + Send + Sync + 'static>(
        &self,
        body: Body,
        stream: SharedByteBufferStream<T>,
    ) -> Result<SendSafeBody, SendableBoxedError> {
        let _span = tracing::span!(tracing::Level::TRACE, "extract").entered();

        tracing::trace!("Executing extraction: max_body_size={:?}, full_body_threshold={}, batch_size={}, max_retries={}", &self.0, self.1, self.2, self.3);

        match body {
            Body::LineFeedBody(headers) => {
                tracing::trace!(
                    "LineFeedBody: returning lineFeed body reader/iterator with headers={:?}",
                    RedactedHeaders(&headers)
                );
                // Decode the content encoding before the line parser reads the
                // bytes, never after it (issue #1220). With no content coding,
                // keep the pre-#1220 chain with no extra buffered layer: that
                // layer turns a reset into a clean end of stream (issue #1252).
                let decoding = super::decompression::response_decoding(&headers, &self.5);
                let mut parser_headers = headers.clone();
                if matches!(&decoding, super::decompression::ResponseDecoding::Decode(_)) {
                    parser_headers.remove(&SimpleHeader::CONTENT_ENCODING);
                }
                let line_feed_iterator: BoxedSendableIterator<LineFeed, BoxedError> = match decoding
                {
                    super::decompression::ResponseDecoding::Unsupported(name) => {
                        return Err(Box::new(HttpReaderError::UnsupportedContentEncoding(name)));
                    }
                    super::decompression::ResponseDecoding::None => {
                        Box::new(SimpleLineFeedIterator::new(headers, stream).with_limits(self.4))
                    }
                    decoding @ super::decompression::ResponseDecoding::Decode(_) => {
                        let decoded =
                            super::decompression::decoding_stream(stream, &decoding, &self.5)?;
                        let buffered = SharedByteBufferStream::rwrite(decoded);
                        Box::new(
                            SimpleLineFeedIterator::new(parser_headers, buffered)
                                .with_limits(self.4),
                        )
                    }
                };
                Ok(SendSafeBody::LineFeedStream(Some(line_feed_iterator)))
            }
            Body::FullBody(headers, optional_max_body_size) => {
                Ok(self.extract_full(&headers, optional_max_body_size, stream))
            }
            Body::LimitedBody(content_length, headers) => {
                tracing::trace!("LimitedBody: streaming limited content body with content_length: {:?}, headers={:?}", &content_length, RedactedHeaders(&headers));

                if content_length == 0 {
                    tracing::trace!("LimitedBody: content length is 0");
                    return Err(Box::new(HttpReaderError::ZeroBodySizeNotAllowed));
                }

                // Check against max_body_size if set
                if let Some(max_size) = self.0 {
                    if content_length > max_size {
                        tracing::trace!(
                            "LimitedBody: content length ({:?}) > max({:})",
                            content_length,
                            max_size
                        );
                        return Err(Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidInput,
                            format!(
                                "content length {content_length:} exceeds max body size {max_size:}"
                            ),
                        )));
                    }
                    tracing::trace!(
                        "LimitedBody: content length ({:?}) < max({:})",
                        content_length,
                        max_size
                    );
                }

                // Always stream — no threshold check
                let batch = BatchReader::new(stream)
                    .batch_size(self.2)
                    .max_consecutive_retries(self.3);

                // Content-Length is a byte count; a value above usize::MAX cannot
                // be addressed in memory, so the truncating u64 -> usize cast is
                // intentional and matches the previous behavior.
                #[allow(clippy::cast_possible_truncation)]
                let content_len = content_length as usize;
                let limited = LimitedBatchStreamReader::new(batch, content_len);
                // Enforce that the promised Content-Length is actually delivered
                let enforcing = ContentLengthEnforcingIterator::new(limited, content_len);
                let stream_reader: BoxedSendableDataIterator<BoxedError> = Box::new(enforcing);

                Ok(SendSafeBody::Stream(Some(stream_reader)))
            }
            Body::ChunkedBody(transfer_encoding, headers) => {
                tracing::trace!(
                    "ChunkedBody: reading transfer_encoding={:?}, headers={:?}",
                    &transfer_encoding,
                    RedactedHeaders(&headers)
                );
                let chunked_iterator = Box::new(
                    SimpleHttpChunkIterator::new(transfer_encoding, headers, stream)
                        .with_limits(self.2, self.4),
                );
                Ok(SendSafeBody::ChunkedStream(Some(chunked_iterator)))
            }
            Body::SseBody(headers) => self.extract_sse(headers, stream),
        }
    }
}

impl<T: std::io::Read + Send + Sync + 'static> HttpRequestReader<SimpleHttpBody, T> {
    #[must_use]
    pub fn simple_tcp_stream(reader: SharedByteBufferStream<T>) -> Self {
        Self::new(reader, SimpleHttpBody::default())
    }

    /// Set the maximum body size limit. If `None`, no limit is enforced.
    #[must_use]
    pub fn with_max_body_size(mut self, max_body_size: Option<u64>) -> Self {
        self.bodies.0 = max_body_size;
        self
    }

    /// Set the threshold for reading bodies fully into memory vs streaming.
    /// Bodies at or below this size are read entirely into memory.
    #[must_use]
    pub fn with_full_body_threshold(mut self, threshold: u64) -> Self {
        self.bodies.1 = threshold;
        self
    }

    /// Set the batch size for streaming reads.
    #[must_use]
    pub fn with_batch_size(mut self, batch_size: usize) -> Self {
        self.bodies.2 = batch_size;
        self
    }

    /// Set the maximum consecutive retries for WouldBlock/TimedOut errors.
    #[must_use]
    pub fn with_max_retries(mut self, max_retries: usize) -> Self {
        self.bodies.3 = max_retries;
        self
    }
}

impl<T: std::io::Read + Send + Sync + 'static> HttpResponseReader<SimpleHttpBody, T> {
    #[must_use]
    pub fn simple_tcp_stream(reader: SharedByteBufferStream<T>) -> Self {
        Self::new(reader, SimpleHttpBody::default())
    }

    /// Set the maximum body size limit. If `None`, no limit is enforced.
    #[must_use]
    pub fn with_max_body_size(mut self, max_body_size: Option<u64>) -> Self {
        self.bodies.0 = max_body_size;
        self
    }

    /// Set the threshold for reading bodies fully into memory vs streaming.
    /// Bodies at or below this size are read entirely into memory.
    #[must_use]
    pub fn with_full_body_threshold(mut self, threshold: u64) -> Self {
        self.bodies.1 = threshold;
        self
    }

    /// Set the batch size for streaming reads.
    #[must_use]
    pub fn with_batch_size(mut self, batch_size: usize) -> Self {
        self.bodies.2 = batch_size;
        self
    }

    /// Set the maximum consecutive retries for WouldBlock/TimedOut errors.
    #[must_use]
    pub fn with_max_retries(mut self, max_retries: usize) -> Self {
        self.bodies.3 = max_retries;
        self
    }
}

/// [`HTTPStreams`] is a http reader that can handle multiple streams of http requests/responses where
/// it will yield an instance of [`HttpRequestReader`] or [`HttpResponseReader`] each time
/// it's `HTTPStreams::read` method is called.
///
/// It is expected that the returned reader is fully exhausted before the next http reader
/// is requested because the stream does not automatically know when the previous data of the last
/// http request has been fully read from the underlying `RawStream`, specifically due to cases
/// where the underlying http request is a chunked or streaming body where we specifically do not
/// know where it ends.
pub struct HTTPStreams<T: std::io::Read + 'static> {
    source: SharedByteBufferStream<T>,
}

// Constructors

impl<T: std::io::Read + 'static> HTTPStreams<T> {
    #[must_use]
    pub fn new(source: SharedByteBufferStream<T>) -> Self {
        Self { source }
    }
}

// Methods

impl<T: std::io::Read + Send + Sync + 'static> HTTPStreams<T> {
    /// `next_request` returns a new [`HttpRequestReader`] to read the next read http request from the
    /// underlying stream allowing you to stream each request as a consecutive unit containing all
    /// its data parts.
    #[must_use]
    pub fn next_request(&self) -> HttpRequestReader<SimpleHttpBody, T> {
        HttpRequestReader::<SimpleHttpBody, T>::new(self.source.clone(), SimpleHttpBody::default())
    }

    /// `next_response` returns a new `HttpResponse` to read the next read http response from the
    /// underlying stream allowing you to stream each response as a consecutive unit containing all
    /// its data parts.
    #[must_use]
    pub fn next_response(&self) -> HttpResponseReader<SimpleHttpBody, T> {
        HttpResponseReader::<SimpleHttpBody, T>::new(self.source.clone(), SimpleHttpBody::default())
    }
}

pub mod http_streams {
    use super::{
        ioutils, HTTPStreams, HttpRequestReader, HttpResponseReader, HttpSendRequestReader,
        HttpSendResponseReader, Read, SimpleHttpBody,
    };

    pub mod no_send {
        use super::{
            ioutils, HTTPStreams, HttpRequestReader, HttpResponseReader, Read, SimpleHttpBody,
        };

        pub fn request_reader<T: Read + 'static>(
            reader: T,
        ) -> HttpRequestReader<SimpleHttpBody, T> {
            let byte_reader = ioutils::SharedByteBufferStream::ref_cell(reader);
            HttpRequestReader::<SimpleHttpBody, T>::new(byte_reader, SimpleHttpBody::default())
        }

        pub fn response_reader<T: Read + 'static>(
            reader: T,
        ) -> HttpResponseReader<SimpleHttpBody, T> {
            let byte_reader = ioutils::SharedByteBufferStream::ref_cell(reader);
            HttpResponseReader::<SimpleHttpBody, T>::new(byte_reader, SimpleHttpBody::default())
        }

        pub fn http_streams<T: Read + 'static>(reader: T) -> HTTPStreams<T> {
            let source = ioutils::SharedByteBufferStream::ref_cell(reader);
            HTTPStreams::new(source)
        }
    }

    pub mod send {

        use super::{
            ioutils, HTTPStreams, HttpRequestReader, HttpResponseReader, HttpSendRequestReader,
            HttpSendResponseReader, Read, SimpleHttpBody,
        };

        pub fn request_reader<T: Read + Send + Sync + 'static>(
            reader: T,
        ) -> HttpSendRequestReader<SimpleHttpBody, T> {
            let byte_reader = ioutils::SharedByteBufferStream::rwrite(reader);
            HttpRequestReader::<SimpleHttpBody, T>::new(byte_reader, SimpleHttpBody::default())
                .into()
        }

        pub fn response_reader<T: Read + Send + Sync + 'static>(
            reader: T,
        ) -> HttpSendResponseReader<SimpleHttpBody, T> {
            let byte_reader = ioutils::SharedByteBufferStream::rwrite(reader);
            HttpResponseReader::<SimpleHttpBody, T>::new(byte_reader, SimpleHttpBody::default())
                .into()
        }

        ///
        /// # Errors
        ///
        /// Returns an error if the operation fails.
        pub fn http_streams<T: Read + Send + Sync + 'static>(reader: T) -> HTTPStreams<T> {
            let source = ioutils::SharedByteBufferStream::rwrite(reader);
            HTTPStreams::new(source)
        }
    }
}

pub trait SimpleServer {
    /// Handles an incoming request.
    ///
    /// # Errors
    ///
    /// Returns an error if handling the request fails.
    fn handle(&self, req: SimpleIncomingRequest) -> Result<SimpleOutgoingResponse, BoxedError>;
}

pub trait CloneableSimpleServer: SimpleServer + Send {
    fn clone_box(&self) -> Box<dyn CloneableSimpleServer>;
}

impl<F> CloneableSimpleServer for F
where
    F: 'static + Clone + Send + SimpleServer,
{
    fn clone_box(&self) -> Box<dyn CloneableSimpleServer> {
        Box::new(self.clone())
    }
}

pub type SimpleFunc = Box<
    dyn CloneableFn<SimpleIncomingRequest, Result<SimpleOutgoingResponse, BoxedError>>
        + Send
        + 'static,
>;

pub struct FuncSimpleServer {
    handler: SimpleFunc,
}

impl FuncSimpleServer {
    pub fn new<F>(f: F) -> Self
    where
        F: CloneableFn<SimpleIncomingRequest, Result<SimpleOutgoingResponse, BoxedError>>
            + Send
            + 'static,
    {
        Self {
            handler: Box::new(f),
        }
    }
}

impl Clone for FuncSimpleServer {
    fn clone(&self) -> Self {
        Self {
            handler: self.handler.clone_box(),
        }
    }
}

impl SimpleServer for FuncSimpleServer {
    fn handle(&self, req: SimpleIncomingRequest) -> Result<SimpleOutgoingResponse, BoxedError> {
        (self.handler)(req)
    }
}

pub struct ServiceActionList(Vec<ServiceAction>);

impl ServiceActionList {
    #[must_use]
    // Public API: `foundation_testing` passes an owned `SimpleMethod`, so the
    // by-value signature must stay.
    #[allow(clippy::needless_pass_by_value)]
    pub fn get_one_matching2(
        &self,
        url: &SimpleUrl,
        method: SimpleMethod,
    ) -> Option<ServiceAction> {
        for endpoint in &self.0 {
            if endpoint.match_head2(url, &method) {
                return Some(endpoint.clone());
            }
        }

        None
    }

    #[must_use]
    pub fn get_matching2(
        &self,
        url: &SimpleUrl,
        method: &SimpleMethod,
    ) -> Option<Vec<ServiceAction>> {
        let mut matches = Vec::new();

        for endpoint in &self.0 {
            if !endpoint.match_head2(url, method) {
                continue;
            }
            matches.push(endpoint.clone());
        }

        if matches.is_empty() {
            return None;
        }

        Some(matches)
    }

    #[must_use]
    pub fn get_one_matching(&self, url: &str, method: &SimpleMethod) -> Option<ServiceAction> {
        for endpoint in &self.0 {
            if endpoint.match_head(url, method) {
                return Some(endpoint.clone());
            }
        }
        None
    }

    #[must_use]
    pub fn get_matching(&self, url: &str, method: &SimpleMethod) -> Option<Vec<ServiceAction>> {
        let mut matches = Vec::new();

        for endpoint in &self.0 {
            if !endpoint.match_head(url, method) {
                continue;
            }
            matches.push(endpoint.clone());
        }

        if matches.is_empty() {
            return None;
        }

        Some(matches)
    }

    #[must_use]
    pub fn new(actions: Vec<ServiceAction>) -> Self {
        Self(actions)
    }
}

#[derive(Clone, Default)]
pub struct DefaultSimpleServer {}

impl SimpleServer for DefaultSimpleServer {
    fn handle(&self, _: SimpleIncomingRequest) -> Result<SimpleOutgoingResponse, BoxedError> {
        SimpleOutgoingResponse::builder()
            .with_status(Status::NoContent)
            .build()
            .map_err(|err| Box::new(err) as BoxedError)
    }
}

pub struct ServiceAction {
    pub route: SimpleUrl,
    pub method: SimpleMethod,
    pub headers: Option<SimpleHeaders>,
    pub body: Box<dyn CloneableSimpleServer + 'static>,
}

impl std::fmt::Debug for ServiceAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceAction")
            .field("route", &self.route)
            .field("method", &self.method)
            .field("headers", &self.headers)
            .field("body", &"CloneableSimpleServer")
            .finish_non_exhaustive()
    }
}

impl Clone for ServiceAction {
    fn clone(&self) -> Self {
        Self {
            body: self.body.clone_box(),
            method: self.method.clone(),
            route: self.route.clone(),
            headers: self.headers.clone(),
        }
    }
}

impl ServiceAction {
    #[must_use]
    pub fn builder() -> ServiceActionBuilder {
        ServiceActionBuilder::new()
    }

    #[must_use]
    pub fn match_head2(&self, url: &SimpleUrl, method: &SimpleMethod) -> bool {
        if &self.method != method {
            return false;
        }

        self.route.matches_other(url)
    }

    #[must_use]
    pub fn match_head(&self, url: &str, method: &SimpleMethod) -> bool {
        if &self.method != method {
            return false;
        }

        self.route.matches_url(url)
    }

    #[must_use]
    pub fn extract_match(
        &self,
        url: &str,
        method: &SimpleMethod,
        headers: Option<SimpleHeaders>,
    ) -> (bool, Option<BTreeMap<String, String>>) {
        if &self.method != method {
            return (false, None);
        }

        let (matched_url, extracted_params) = self.route.extract_matched_url(url);
        if !matched_url {
            return (false, None);
        }

        match (&self.headers, headers) {
            (Some(inner), Some(expected)) => {
                if inner == &expected {
                    return (matched_url, extracted_params);
                }
                (false, None)
            }
            (Some(_), None) => (false, None),
            (None, Some(_) | None) => (matched_url, extracted_params),
        }
    }
}

pub struct ServiceActionBuilder {
    method: Option<SimpleMethod>,
    route: Option<SimpleUrl>,
    headers: Option<SimpleHeaders>,
    body: Option<Box<dyn CloneableSimpleServer + Send + 'static>>,
}

impl Default for ServiceActionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ServiceActionBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            method: None,
            route: None,
            headers: None,
            body: None,
        }
    }

    #[must_use]
    pub fn with_headers(mut self, headers: BTreeMap<SimpleHeader, Vec<String>>) -> Self {
        self.headers = Some(headers);
        self
    }

    #[must_use]
    pub fn with_method(mut self, method: SimpleMethod) -> Self {
        self.method = Some(method);
        self
    }

    #[must_use]
    pub fn add_header<H: Into<SimpleHeader>, J: Into<String>>(mut self, key: H, value: J) -> Self {
        let mut headers = self.headers.unwrap_or_default();

        let key_str: SimpleHeader = key.into();
        let value_str: String = value.into();
        if let Some(header_values) = headers.get_mut(&key_str) {
            header_values.push(value_str);
        } else {
            headers.insert(key_str, vec![value_str]);
        }

        self.headers = Some(headers);
        self
    }

    #[must_use]
    pub fn with_body(mut self, body: impl CloneableSimpleServer + 'static) -> Self {
        self.body = Some(Box::new(body));
        self
    }

    #[must_use]
    pub fn with_route<I: Into<String>>(mut self, route: I) -> Self {
        self.route = Some(SimpleUrl::url_with_query(route.into()));
        self
    }

    /// Builds the service action.
    ///
    /// # Errors
    /// Returns an error if the route is not provided or if building fails.
    pub fn build(self) -> SimpleHttpResult<ServiceAction> {
        let Some(route) = self.route else {
            return Err(SimpleHttpError::NoRouteProvided);
        };

        let method = match self.method {
            Some(inner) => inner,
            None => SimpleMethod::GET,
        };

        let Some(body) = self.body else {
            return Err(SimpleHttpError::NoBodyProvided);
        };

        Ok(ServiceAction {
            headers: self.headers,
            method,
            route,
            body,
        })
    }
}
