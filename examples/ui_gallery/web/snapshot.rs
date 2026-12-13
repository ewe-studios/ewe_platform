//! Read a bounded Gallery snapshot one reference at a time.

use super::ByteReader;
use crate::{GalleryError, ServerReference};

const HEADER: [&[u8]; 4] = [b"{", b"\"images\"", b":", b"["];

#[derive(Clone, Copy)]
enum Phase {
    Header(usize),
    Entry { allow_end: bool },
    Separator,
    Trailer,
    End,
}

pub(super) struct SnapshotReader {
    reader: ByteReader,
    buffer: Vec<u8>,
    offset: usize,
    total: usize,
    maximum: usize,
    phase: Phase,
}

impl SnapshotReader {
    pub(super) fn new(reader: ByteReader, maximum: usize) -> Self {
        Self {
            reader,
            buffer: Vec::new(),
            offset: 0,
            total: 0,
            maximum,
            phase: Phase::Header(0),
        }
    }

    fn available(&self) -> &[u8] {
        &self.buffer[self.offset..]
    }

    fn skip_space(&mut self) {
        self.offset += self
            .available()
            .iter()
            .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
            .count();
    }

    fn accept(&mut self, expected: &[u8]) -> Result<bool, GalleryError> {
        let available = self.available();
        let count = expected.len().min(available.len());
        if available[..count] != expected[..count] {
            return Err(GalleryError::InvalidSnapshot("Unexpected JSON token"));
        }
        if count < expected.len() {
            return Ok(false);
        }
        self.offset += count;
        Ok(true)
    }

    async fn fill(&mut self) -> Result<bool, GalleryError> {
        let Some(chunk) = self.reader.next().await? else {
            return Ok(false);
        };
        self.total = self.total.saturating_add(chunk.len());
        if self.total > self.maximum {
            return Err(GalleryError::Limit("Snapshot body bytes"));
        }
        self.buffer.drain(..self.offset);
        self.offset = 0;
        self.buffer.extend(chunk);
        Ok(true)
    }

    pub(super) async fn next(&mut self) -> Result<Option<ServerReference>, GalleryError> {
        loop {
            self.skip_space();
            match self.phase {
                Phase::Header(index) => {
                    if self.accept(HEADER[index])? {
                        self.phase = if index + 1 == HEADER.len() {
                            Phase::Entry { allow_end: true }
                        } else {
                            Phase::Header(index + 1)
                        };
                        continue;
                    }
                }
                Phase::Entry { allow_end } => {
                    if allow_end && self.available().first() == Some(&b']') {
                        self.offset += 1;
                        self.phase = Phase::Trailer;
                        continue;
                    }
                    let mut items = serde_json::Deserializer::from_slice(self.available())
                        .into_iter::<ServerReference>();
                    match items.next() {
                        Some(Ok(reference)) => {
                            self.offset += items.byte_offset();
                            self.phase = Phase::Separator;
                            return Ok(Some(reference));
                        }
                        Some(Err(error)) if !error.is_eof() => {
                            return Err(GalleryError::Source(error.to_string()));
                        }
                        _ => {}
                    }
                }
                Phase::Separator => match self.available().first() {
                    Some(b',') => {
                        self.offset += 1;
                        self.phase = Phase::Entry { allow_end: false };
                        continue;
                    }
                    Some(b']') => {
                        self.offset += 1;
                        self.phase = Phase::Trailer;
                        continue;
                    }
                    Some(_) => {
                        return Err(GalleryError::InvalidSnapshot("Expected an image separator"));
                    }
                    None => {}
                },
                Phase::Trailer => {
                    if self.accept(b"}")? {
                        self.phase = Phase::End;
                        continue;
                    }
                }
                Phase::End => {
                    if !self.available().is_empty() {
                        return Err(GalleryError::InvalidSnapshot("Extra snapshot data"));
                    }
                    if !self.fill().await? {
                        return Ok(None);
                    }
                    continue;
                }
            }
            if !self.fill().await? {
                return Err(GalleryError::InvalidSnapshot("Incomplete JSON snapshot"));
            }
        }
    }
}
