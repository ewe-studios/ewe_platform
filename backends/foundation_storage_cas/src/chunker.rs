//! Streaming fixed-size and Fast Content-Defined Chunking (`FastCDC`) splitters.

/// Streaming fixed-size byte chunker.
#[derive(Clone, Debug)]
pub struct FixedChunker {
    chunk_size: usize,
    buffer: Vec<u8>,
}

impl FixedChunker {
    /// Creates a new fixed-size chunker for `chunk_size` bytes.
    #[must_use]
    pub fn new(chunk_size: usize) -> Self {
        Self {
            chunk_size,
            buffer: Vec::new(),
        }
    }

    /// Returns the configured fixed chunk size.
    #[must_use]
    pub const fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Feeds `data` into the chunker and returns any completed chunks.
    pub fn push(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        let _ = (&self.buffer, self.chunk_size, data);
        todo!("Story 15 Step 2")
    }

    /// Flushes any remaining buffered bytes as the final chunk.
    pub fn finish(&mut self) -> Option<Vec<u8>> {
        let _ = &self.buffer;
        todo!("Story 15 Step 2")
    }
}

/// Streaming Fast Content-Defined Chunking (`FastCDC`) byte splitter.
#[derive(Clone, Debug)]
pub struct FastCdcChunker {
    min_size: usize,
    avg_size: usize,
    max_size: usize,
    buffer: Vec<u8>,
}

impl FastCdcChunker {
    /// Creates a new `FastCDC` chunker with validated size bounds.
    #[must_use]
    pub fn new(min_size: usize, avg_size: usize, max_size: usize) -> Self {
        Self {
            min_size,
            avg_size,
            max_size,
            buffer: Vec::new(),
        }
    }

    /// Returns the configured `(min_size, avg_size, max_size)` bounds.
    #[must_use]
    pub const fn bounds(&self) -> (usize, usize, usize) {
        (self.min_size, self.avg_size, self.max_size)
    }

    /// Feeds `data` into the chunker and returns any completed chunks.
    pub fn push(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        let _ = (
            &self.buffer,
            self.min_size,
            self.avg_size,
            self.max_size,
            data,
        );
        todo!("Story 15 Step 2")
    }

    /// Flushes any remaining buffered bytes as the final chunk.
    pub fn finish(&mut self) -> Option<Vec<u8>> {
        let _ = &self.buffer;
        todo!("Story 15 Step 2")
    }
}
