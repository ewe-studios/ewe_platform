//! Streaming fixed-size and Fast Content-Defined Chunking (`FastCDC`) splitters.

/// Deterministic 256-entry 64-bit Gear hash table generated at compile time.
const GEAR_TABLE: [u64; 256] = build_gear_table();

const fn build_gear_table() -> [u64; 256] {
    let mut table = [0_u64; 256];
    let mut state: u64 = 0x243f_6a88_85a3_08d3;
    let mut idx = 0;
    while idx < 256 {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        table[idx] = z ^ (z >> 31);
        idx += 1;
    }
    table
}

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
        if self.chunk_size == 0 || data.is_empty() {
            return Vec::new();
        }

        let mut chunks = Vec::new();
        let mut slice = data;

        if !self.buffer.is_empty() {
            let needed = self.chunk_size.saturating_sub(self.buffer.len());
            if slice.len() < needed {
                self.buffer.extend_from_slice(slice);
                return chunks;
            }
            self.buffer.extend_from_slice(&slice[..needed]);
            chunks.push(core::mem::take(&mut self.buffer));
            slice = &slice[needed..];
        }

        while slice.len() >= self.chunk_size {
            chunks.push(slice[..self.chunk_size].to_vec());
            slice = &slice[self.chunk_size..];
        }

        if !slice.is_empty() {
            self.buffer.extend_from_slice(slice);
        }

        chunks
    }

    /// Flushes any remaining buffered bytes as the final chunk.
    pub fn finish(&mut self) -> Option<Vec<u8>> {
        if self.buffer.is_empty() {
            None
        } else {
            Some(core::mem::take(&mut self.buffer))
        }
    }
}

/// Streaming Fast Content-Defined Chunking (`FastCDC`) byte splitter.
#[derive(Clone, Debug)]
pub struct FastCdcChunker {
    min_size: usize,
    avg_size: usize,
    max_size: usize,
    mask_s: u64,
    mask_l: u64,
    buffer: Vec<u8>,
    cursor: usize,
    hash: u64,
}

impl FastCdcChunker {
    /// Creates a new `FastCDC` chunker with validated size bounds.
    #[must_use]
    pub fn new(min_size: usize, avg_size: usize, max_size: usize) -> Self {
        let bits = avg_size.next_power_of_two().trailing_zeros().clamp(6, 62);
        let mask_s = (1_u64 << (bits + 1)) - 1;
        let mask_l = (1_u64 << (bits - 1)) - 1;
        Self {
            min_size,
            avg_size,
            max_size,
            mask_s,
            mask_l,
            buffer: Vec::new(),
            cursor: 0,
            hash: 0,
        }
    }

    /// Returns the configured `(min_size, avg_size, max_size)` bounds.
    #[must_use]
    pub const fn bounds(&self) -> (usize, usize, usize) {
        (self.min_size, self.avg_size, self.max_size)
    }

    /// Feeds `data` into the chunker and returns any completed chunks.
    pub fn push(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        if self.max_size == 0 || data.is_empty() {
            return Vec::new();
        }

        self.buffer.extend_from_slice(data);
        let mut chunks = Vec::new();

        loop {
            let mut cut_at: Option<usize> = None;
            let scan_limit = self.buffer.len().min(self.max_size);

            while self.cursor < scan_limit {
                let byte = self.buffer[self.cursor];
                self.hash = (self.hash << 1).wrapping_add(GEAR_TABLE[usize::from(byte)]);
                self.cursor += 1;

                if self.cursor >= self.max_size {
                    cut_at = Some(self.max_size);
                    break;
                }
                if self.cursor >= self.min_size {
                    let mask = if self.cursor < self.avg_size {
                        self.mask_s
                    } else {
                        self.mask_l
                    };
                    if (self.hash & mask) == 0 {
                        cut_at = Some(self.cursor);
                        break;
                    }
                }
            }

            let Some(cut_len) = cut_at else {
                break;
            };

            let chunk: Vec<u8> = self.buffer.drain(..cut_len).collect();
            chunks.push(chunk);
            self.cursor = 0;
            self.hash = 0;
        }

        chunks
    }

    /// Flushes any remaining buffered bytes as the final chunk.
    pub fn finish(&mut self) -> Option<Vec<u8>> {
        self.cursor = 0;
        self.hash = 0;
        if self.buffer.is_empty() {
            None
        } else {
            Some(core::mem::take(&mut self.buffer))
        }
    }
}
