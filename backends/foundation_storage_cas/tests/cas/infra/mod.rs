//! Stream and deterministic payload helpers for CAS acceptance tests.

use core::pin::Pin;
use core::task::{Context, Poll};
use std::collections::VecDeque;

use foundation_storage_cas::{CasByteStream, CasError};
use futures_core::Stream;

/// Stream that yields caller-supplied byte slices in order.
struct SliceListStream {
    slices: VecDeque<Vec<u8>>,
}

impl Stream for SliceListStream {
    type Item = Result<Vec<u8>, CasError>;

    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Poll::Ready(self.slices.pop_front().map(Ok))
    }
}

/// Builds a [`CasByteStream`] from an explicit list of byte slices.
pub fn stream_from_slices(slices: Vec<Vec<u8>>) -> CasByteStream<'static> {
    Box::pin(SliceListStream {
        slices: slices.into(),
    })
}

/// Drains a [`CasByteStream`] into one contiguous byte vector.
///
/// # Errors
///
/// Returns the first [`CasError`] emitted by `stream`.
pub async fn collect_stream(mut stream: CasByteStream<'_>) -> Result<Vec<u8>, CasError> {
    let mut out = Vec::new();
    while let Some(chunk) = next_item(&mut stream).await {
        out.extend_from_slice(&chunk?);
    }
    Ok(out)
}

async fn next_item(stream: &mut CasByteStream<'_>) -> Option<Result<Vec<u8>, CasError>> {
    core::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await
}

/// Generates a deterministic pseudo-random byte payload of `len` bytes from `seed`.
#[must_use]
pub fn deterministic_bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut state = if seed == 0 {
        0x9e37_79b9_7f4a_7c15
    } else {
        seed
    };
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push((state & 0xff) as u8);
    }
    out
}

/// Splits `bytes` into irregular slice sizes to test chunker framing invariance.
#[must_use]
pub fn irregular_slices(bytes: &[u8]) -> Vec<Vec<u8>> {
    const PATTERN: [usize; 7] = [13, 257, 1, 509, 73, 1021, 19];
    let mut out = Vec::new();
    let mut offset = 0;
    let mut step = 0;
    while offset < bytes.len() {
        let take = PATTERN[step % PATTERN.len()].min(bytes.len() - offset);
        out.push(bytes[offset..offset + take].to_vec());
        offset += take;
        step += 1;
    }
    out
}
