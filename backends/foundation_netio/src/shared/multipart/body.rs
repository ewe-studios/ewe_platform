//! A `multipart/form-data` request body built from named parts.
//!
//! API clients for multipart endpoints take this type instead of hand-written
//! boundary text.

use std::collections::VecDeque;
#[cfg(not(target_family = "wasm"))]
use std::fs::File;
use std::io::{self, Cursor, Read as _};
use std::path::PathBuf;

use foundation_compact::rng::Rng;
use foundation_context::Ctx;
use foundation_core::io::readers::Data;

use crate::shared::http::{SendSafeBody, SimpleHeader};
use crate::PreparedRequestBuilder;

/// One part of a `multipart/form-data` body.
#[derive(Clone, PartialEq, Eq)]
pub struct MultipartPart {
    /// The form field name.
    pub name: String,
    /// The file name, for a file part.
    pub filename: Option<String>,
    /// The media type of this part.
    pub content_type: Option<String>,
    /// The bytes of this part.
    pub data: Vec<u8>,
    file: Option<PathBuf>,
}

impl std::fmt::Debug for MultipartPart {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MultipartPart")
            .field("name", &self.name)
            .field("filename", &self.filename)
            .field("content_type", &self.content_type)
            .finish_non_exhaustive()
    }
}

impl MultipartPart {
    /// A part with a name and its bytes.
    #[must_use]
    pub fn new(name: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            filename: None,
            content_type: None,
            data: data.into(),
            file: None,
        }
    }

    /// A part whose bytes come from a file during upload.
    #[must_use]
    pub fn file(name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self {
            file: Some(path.into()),
            ..Self::new(name, Vec::new())
        }
    }

    /// The same part with a file name.
    #[must_use]
    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    /// The same part with a media type.
    #[must_use]
    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }
}

/// A `multipart/form-data` body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultipartBody {
    /// The boundary between parts.
    pub boundary: String,
    /// The parts, in wire order.
    pub parts: Vec<MultipartPart>,
    chunk_bytes: std::num::NonZeroUsize,
}

impl Default for MultipartBody {
    fn default() -> Self {
        Self {
            boundary: String::new(),
            parts: Vec::new(),
            chunk_bytes: std::num::NonZeroUsize::new(8 * 1024)
                .unwrap_or(std::num::NonZeroUsize::MIN),
        }
    }
}

impl MultipartBody {
    /// An empty body. Set a boundary before sending it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same body with another boundary.
    #[must_use]
    pub fn with_boundary(mut self, boundary: impl Into<String>) -> Self {
        self.boundary = boundary.into();
        self
    }

    /// Generate a separate boundary for one upload with the context's random source.
    ///
    /// # Errors
    ///
    /// Returns an error when the context has no available random source.
    pub fn with_random_boundary(self, ctx: &Ctx) -> io::Result<Self> {
        let rng = ctx.try_rng().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "the context has no random source")
        })?;
        let mut rng = rng
            .lock()
            .map_err(|_| io::Error::other("the random source is locked"))?;
        Ok(self.with_boundary(format!(
            "ewe-{:016x}{:016x}",
            rng.next_u64(),
            rng.next_u64()
        )))
    }

    /// The same body with one more part.
    #[must_use]
    pub fn with_part(mut self, part: MultipartPart) -> Self {
        self.parts.push(part);
        self
    }

    /// Set the upload chunk size. The default matches the standard buffered reader at 8 KiB.
    #[must_use]
    pub fn with_chunk_bytes(mut self, bytes: std::num::NonZeroUsize) -> Self {
        self.chunk_bytes = bytes;
        self
    }

    /// The `Content-Type` of this body.
    #[must_use]
    pub fn content_type(&self) -> String {
        format!("multipart/form-data; boundary={}", self.boundary)
    }

    /// Add a multipart body with its content type and length.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid boundary or an unreadable file.
    pub fn populate(&self, builder: PreparedRequestBuilder) -> io::Result<PreparedRequestBuilder> {
        self.validate_boundary()?;
        let mut sections: VecDeque<(Box<dyn io::Read + Send + Sync>, u64)> = VecDeque::new();
        for part in &self.parts {
            let header = self.part_header(part);
            let header_len = header.len() as u64;
            sections.push_back((Box::new(Cursor::new(header)), header_len));
            if let Some(path) = &part.file {
                #[cfg(not(target_family = "wasm"))]
                {
                    let file = File::open(path)?;
                    let size = file.metadata()?.len();
                    sections.push_back((Box::new(file), size));
                }
                #[cfg(target_family = "wasm")]
                {
                    let _ = path;
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "file parts are not supported on wasm",
                    ));
                }
            } else {
                sections.push_back((
                    Box::new(Cursor::new(part.data.clone())),
                    part.data.len() as u64,
                ));
            }
            sections.push_back((Box::new(Cursor::new(b"\r\n")), 2));
        }
        let end = format!("--{}--\r\n", self.boundary);
        let end_len = end.len() as u64;
        sections.push_back((Box::new(Cursor::new(end.into_bytes())), end_len));
        let len = sections.iter().try_fold(0_u64, |total, (_, len)| {
            total
                .checked_add(*len)
                .ok_or_else(|| io::Error::other("multipart body exceeds the maximum length"))
        })?;

        let chunk_bytes = self.chunk_bytes.get();
        let stream = std::iter::from_fn(move || {
            while let Some((reader, remaining)) = sections.front_mut() {
                if *remaining == 0 {
                    sections.pop_front();
                    continue;
                }
                let take = usize::try_from(*remaining)
                    .unwrap_or(chunk_bytes)
                    .min(chunk_bytes);
                let mut block = vec![0; take];
                let read = reader.read_exact(&mut block);
                if let Err(error) = read {
                    sections.clear();
                    return Some(Err(Box::new(error) as _));
                }
                *remaining -= block.len() as u64;
                return Some(Ok(Data::Bytes(block)));
            }
            None
        });
        Ok(builder
            .header(SimpleHeader::CONTENT_TYPE, self.content_type())
            .header(SimpleHeader::CONTENT_LENGTH, len.to_string())
            .body(SendSafeBody::Stream(Some(Box::new(stream)))))
    }

    /// The content type and the encoded bytes of this body.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid boundary or an unreadable file.
    pub fn encode(&self) -> io::Result<(String, Vec<u8>)> {
        self.validate_boundary()?;
        let mut bytes = Vec::new();
        for part in &self.parts {
            bytes.extend_from_slice(&self.part_header(part));
            if let Some(path) = &part.file {
                #[cfg(not(target_family = "wasm"))]
                {
                    File::open(path)?.read_to_end(&mut bytes)?;
                }
                #[cfg(target_family = "wasm")]
                {
                    let _ = path;
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "file parts are not supported on wasm",
                    ));
                }
            } else {
                bytes.extend_from_slice(&part.data);
            }
            bytes.extend_from_slice(b"\r\n");
        }
        bytes.extend_from_slice(format!("--{}--\r\n", self.boundary).as_bytes());
        Ok((self.content_type(), bytes))
    }

    fn validate_boundary(&self) -> io::Result<()> {
        // RFC 2046 allows a boundary of 1 to 70 bytes. Use unquoted header characters.
        if self.boundary.is_empty()
            || self.boundary.len() > 70
            || !self
                .boundary
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"'._+-".contains(&byte))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the multipart body needs a valid boundary",
            ));
        }
        Ok(())
    }

    fn part_header(&self, part: &MultipartPart) -> Vec<u8> {
        let mut output = format!(
            "--{}\r\nContent-Disposition: form-data; name=\"{}\"",
            self.boundary, part.name,
        );
        if let Some(filename) = &part.filename {
            output.push_str("; filename=\"");
            output.push_str(filename);
            output.push('"');
        }
        output.push_str("\r\n");
        if let Some(content_type) = &part.content_type {
            output.push_str("Content-Type: ");
            output.push_str(content_type);
            output.push_str("\r\n");
        }
        output.push_str("\r\n");
        output.into_bytes()
    }
}
