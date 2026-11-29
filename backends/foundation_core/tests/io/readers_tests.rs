//! Tests for `io::readers`: `BatchReader` and the stream/EOF/limited readers
//! built on it.

use foundation_core::io::readers::*;
use std::io::{self, Cursor, Read};

// -- BatchReader tests (UNCHANGED — already uses Data enum) --

#[test]
fn batch_reader_normal_reads() {
    let data = b"hello world";
    let reader = BatchReader::new(Cursor::new(data.to_vec())).batch_size(5);
    let results: Vec<_> = reader.collect();

    assert_eq!(results.len(), 3);
    for r in &results {
        assert!(r.is_ok());
        match r.as_ref().unwrap() {
            Data::Bytes(b) => assert_ne!(b.as_slice(), &[] as &[u8]),
            Data::Retry => panic!("unexpected retry"),
        }
    }
}

#[test]
fn batch_reader_empty_source_eof() {
    let reader = BatchReader::new(Cursor::new(Vec::<u8>::new()));
    let results: Vec<_> = reader.collect();
    assert!(results.is_empty());
}

#[test]
fn batch_reader_would_block_handling() {
    struct WouldBlockReader {
        calls: usize,
        data: Vec<u8>,
        pos: usize,
    }

    impl Read for WouldBlockReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls % 2 == 1 && self.pos < self.data.len() {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "would block"));
            }
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = std::cmp::min(buf.len(), self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let reader = BatchReader::new(WouldBlockReader {
        calls: 0,
        data: b"test".to_vec(),
        pos: 0,
    })
    .batch_size(4);

    let results: Vec<_> = reader.collect();
    let mut got_retry = false;
    let mut got_bytes = false;
    for r in &results {
        match r.as_ref().unwrap() {
            Data::Retry => got_retry = true,
            Data::Bytes(_) => got_bytes = true,
        }
    }
    assert!(got_retry);
    assert!(got_bytes);
}

#[test]
fn batch_reader_retry_limit_exceeded() {
    struct AlwaysWouldBlock;
    impl Read for AlwaysWouldBlock {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"))
        }
    }

    let reader = BatchReader::new(AlwaysWouldBlock).max_consecutive_retries(3);
    let results: Vec<_> = reader.collect();

    assert_eq!(results.len(), 4);
    assert!(results.last().unwrap().is_err());
}

#[test]
fn batch_reader_eof_on_zero_read_false() {
    struct ZeroThenData {
        calls: usize,
    }
    impl Read for ZeroThenData {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls <= 2 {
                Ok(0)
            } else if self.calls == 3 {
                buf[0] = b'x';
                Ok(1)
            } else {
                Ok(0)
            }
        }
    }

    let reader = BatchReader::new(ZeroThenData { calls: 0 })
        .eof_on_zero_read(false)
        .max_consecutive_retries(5);

    let results: Vec<_> = reader.take(4).collect();
    assert_eq!(results.len(), 4);
    assert!(matches!(results[0].as_ref().unwrap(), Data::Retry));
    assert!(matches!(results[1].as_ref().unwrap(), Data::Retry));
    assert!(matches!(results[2].as_ref().unwrap(), Data::Bytes(_)));
}

// -- FullBodyReader tests (converted to iterator pattern) --

#[test]
fn full_body_reader_complete_read() {
    let data = b"hello world";
    let reader = FullBodyReader::new(BatchReader::new(Cursor::new(data.to_vec())), data.len());

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn full_body_reader_partial_reads() {
    struct OneByteReader {
        data: Vec<u8>,
        pos: usize,
    }
    impl Read for OneByteReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            buf[0] = self.data[self.pos];
            self.pos += 1;
            Ok(1)
        }
    }

    let data = b"hello";
    let reader = FullBodyReader::new(
        BatchReader::new(OneByteReader {
            data: data.to_vec(),
            pos: 0,
        }),
        data.len(),
    );

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn full_body_reader_retry_handling() {
    struct RetryReader {
        data: Vec<u8>,
        pos: usize,
        calls: usize,
    }
    impl Read for RetryReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls.is_multiple_of(3) {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"));
            }
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = std::cmp::min(buf.len(), self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let data = b"hello world test";
    let reader = FullBodyReader::new(
        BatchReader::new(RetryReader {
            data: data.to_vec(),
            pos: 0,
            calls: 0,
        }),
        data.len(),
    );

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn full_body_reader_unexpected_eof() {
    let data = b"hi";
    let reader = FullBodyReader::new(BatchReader::new(Cursor::new(data.to_vec())), 10);

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_ne!(collected.len(), 10);
    assert_eq!(collected, data);
}

#[test]
fn full_body_reader_retry_limit_exceeded() {
    struct AlwaysWouldBlock;
    impl Read for AlwaysWouldBlock {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"))
        }
    }

    let reader = FullBodyReader::new(
        BatchReader::new(AlwaysWouldBlock).max_consecutive_retries(3),
        10,
    );

    let results: Vec<_> = reader.collect();
    // Should get an error after retries exhausted
    assert!(results.iter().any(std::result::Result::is_err));
}

// -- BatchStreamReader tests (updated: now exposes Data::Retry) --

#[test]
fn batch_stream_reader_exposes_retries() {
    struct AlternatingReader {
        data: Vec<u8>,
        pos: usize,
        calls: usize,
    }
    impl Read for AlternatingReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls % 2 == 1 && self.pos < self.data.len() {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"));
            }
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = std::cmp::min(buf.len(), self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let batch = BatchReader::new(AlternatingReader {
        data: b"hello".to_vec(),
        pos: 0,
        calls: 0,
    })
    .batch_size(5);

    let stream = BatchStreamReader::new(batch);

    let mut got_retry = false;
    let mut got_bytes = false;

    for result in stream {
        match result.unwrap() {
            Data::Retry => got_retry = true,
            Data::Bytes(_) => got_bytes = true,
        }
    }

    assert!(got_retry, "Should expose Data::Retry");
    assert!(got_bytes, "Should expose Data::Bytes");
}

#[test]
fn batch_stream_reader_propagates_errors() {
    struct ErrorReader;
    impl Read for ErrorReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::ConnectionReset, "reset"))
        }
    }

    let batch = BatchReader::new(ErrorReader);
    let stream = BatchStreamReader::new(batch);
    let results: Vec<_> = stream.collect();

    assert_eq!(results.len(), 1);
    assert!(results[0].is_err());
}

#[test]
fn batch_stream_reader_empty_source() {
    let batch = BatchReader::new(Cursor::new(Vec::<u8>::new()));
    let stream = BatchStreamReader::new(batch);
    let results: Vec<_> = stream.collect();
    assert!(results.is_empty());
}

// -- EofReader tests (converted to iterator pattern) --

#[test]
fn eof_reader_complete_read() {
    let data = b"hello world test data";
    let batch = BatchReader::new(Cursor::new(data.to_vec()))
        .batch_size(512)
        .max_consecutive_retries(100);
    let reader = EofReader::new(batch);

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn eof_reader_with_max_size() {
    // Test EOFStreamReader with LimitedEOFStreamReader for max size
    let data = b"hello world";
    let batch = BatchReader::new(Cursor::new(data.to_vec()))
        .batch_size(512)
        .max_consecutive_retries(100);
    let reader = LimitedEOFStreamReader::new(batch, 20);

    let collected: Vec<u8> = reader
        .filter_map(|r| {
            tracing::info!("Filtering first filter map with: {:?}", &r);
            r.ok()
        })
        .filter_map(|d| {
            tracing::info!("Filtering results with: {:?}", &d);
            match d {
                Data::Bytes(b) => Some(b),
                Data::Retry => None,
            }
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
    println!("Results generarted from first reader: {collected:?}");

    // Test exceeding cap
    let batch = BatchReader::new(Cursor::new(data.to_vec()))
        .batch_size(512)
        .max_consecutive_retries(100);
    let reader = LimitedEOFStreamReader::new(batch, 5);

    let results: Vec<Result<Data, Box<dyn std::error::Error + 'static>>> = reader.collect();
    println!("Results generarted from reader: {results:?}");
    assert!(!results.is_empty());
}

#[test]
fn eof_reader_partial_reads() {
    struct OneByteReader {
        data: Vec<u8>,
        pos: usize,
    }
    impl Read for OneByteReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            buf[0] = self.data[self.pos];
            self.pos += 1;
            Ok(1)
        }
    }

    let data = b"hello";
    let batch = BatchReader::new(OneByteReader {
        data: data.to_vec(),
        pos: 0,
    })
    .batch_size(512)
    .max_consecutive_retries(100);
    let reader = EofReader::new(batch);

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn eof_reader_retry_handling() {
    struct RetryReader {
        data: Vec<u8>,
        pos: usize,
        calls: usize,
    }
    impl Read for RetryReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls.is_multiple_of(3) {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"));
            }
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = std::cmp::min(buf.len(), self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let data = b"hello world test";
    let batch = BatchReader::new(RetryReader {
        data: data.to_vec(),
        pos: 0,
        calls: 0,
    })
    .batch_size(512)
    .max_consecutive_retries(100);
    let reader = EofReader::new(batch);

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn eof_reader_retry_limit_exceeded() {
    struct AlwaysWouldBlock;
    impl Read for AlwaysWouldBlock {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"))
        }
    }

    let batch = BatchReader::new(AlwaysWouldBlock).max_consecutive_retries(3);
    let reader = EofReader::new(batch);

    let results: Vec<_> = reader.collect();
    assert!(results.iter().any(std::result::Result::is_err));
}

#[test]
fn eof_reader_empty_source() {
    let batch = BatchReader::new(Cursor::new(Vec::<u8>::new()));
    let reader = EofReader::new(batch);

    let collected: Vec<u8> = reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, [] as [u8; 0]);
}

// -- DataBytesIterator tests --

#[test]
#[allow(deprecated)]
fn data_bytes_iterator_filters_retries() {
    struct AlternatingRetryReader {
        data: Vec<u8>,
        pos: usize,
        calls: usize,
    }
    impl Read for AlternatingRetryReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls % 2 == 1 && self.pos < self.data.len() {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"));
            }
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = std::cmp::min(buf.len(), self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let batch = BatchReader::new(AlternatingRetryReader {
        data: b"test".to_vec(),
        pos: 0,
        calls: 0,
    })
    .batch_size(5);
    let data_stream = BatchStreamReader::new(batch);
    let wrapped = DataBytesIterator::new(data_stream);

    for result in wrapped {
        assert!(result.is_ok());
    }
}

#[test]
#[allow(deprecated)]
fn data_bytes_iterator_propagates_errors() {
    struct ErrorReader;
    impl Read for ErrorReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::ConnectionReset, "reset"))
        }
    }

    let batch = BatchReader::new(ErrorReader);
    let data_stream = BatchStreamReader::new(batch);
    let mut wrapped = DataBytesIterator::new(data_stream);

    assert!(wrapped.next().unwrap().is_err());
}

#[test]
#[allow(deprecated)]
fn data_bytes_iterator_empty_source() {
    let batch = BatchReader::new(Cursor::new(Vec::<u8>::new()));
    let data_stream = BatchStreamReader::new(batch);
    let mut wrapped = DataBytesIterator::new(data_stream);

    assert!(wrapped.next().is_none());
}

// -- LimitedBatchStreamReader tests --

#[test]
fn limited_batch_stream_reader_stops_at_cap() {
    let data = b"hello world";
    let batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(5);
    let mut limited = LimitedBatchStreamReader::new(batch, 5);

    let first = limited.next().unwrap().unwrap();
    assert!(matches!(first, Data::Bytes(ref b) if b == b"hello"));

    // Should stop at cap
    assert!(limited.next().is_none());
}

#[test]
fn limited_batch_stream_reader_exposes_retries() {
    struct RetryThenDataReader {
        data: Vec<u8>,
        pos: usize,
        calls: usize,
    }
    impl Read for RetryThenDataReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            if self.calls == 1 {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"));
            }
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = std::cmp::min(buf.len(), self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let batch = BatchReader::new(RetryThenDataReader {
        data: b"test".to_vec(),
        pos: 0,
        calls: 0,
    })
    .batch_size(100);
    let mut limited = LimitedBatchStreamReader::new(batch, 100);

    assert!(matches!(limited.next(), Some(Ok(Data::Retry))));
    assert!(matches!(limited.next(), Some(Ok(Data::Bytes(_)))));
}

// -- EOFStreamReader tests --

#[test]
fn eof_stream_reader_reads_until_eof() {
    let data = b"hello world";
    let batch = BatchReader::new(Cursor::new(data.to_vec()))
        .batch_size(512)
        .eof_on_zero_read(true);
    let eof_reader = EOFStreamReader::new(batch);

    let collected: Vec<u8> = eof_reader
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

#[test]
fn eof_stream_reader_exposes_retries() {
    struct RetryReader;
    impl Read for RetryReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"))
        }
    }

    let batch = BatchReader::new(RetryReader).eof_on_zero_read(false);
    let mut eof_reader = EOFStreamReader::new(batch);

    assert!(matches!(eof_reader.next(), Some(Ok(Data::Retry))));
}

// -- LimitedEOFStreamReader tests --

#[test]
fn limited_eof_stream_reader_enforces_max() {
    let data = b"hello world this is long";
    let batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(10);
    let limited = LimitedEOFStreamReader::new(batch, 10);

    let mut collected = Vec::new();
    for result in limited {
        match result {
            Ok(Data::Bytes(bytes)) => collected.extend(bytes),
            Ok(Data::Retry) => {}
            Err(e) => {
                // no error is returned as reader forces cap to only specific size.
                // never exceeding it
                panic!("got an error form reader and should not occur: {e:?}");
            }
        }
    }
    assert_ne!(collected, Vec::<u8>::new());
}

#[test]
fn limited_eof_stream_reader_under_limit() {
    let data = b"short";
    let batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(100);
    let limited = LimitedEOFStreamReader::new(batch, 100);

    let collected: Vec<u8> = limited
        .filter_map(std::result::Result::ok)
        .filter_map(|d| match d {
            Data::Bytes(b) => Some(b),
            Data::Retry => None,
        })
        .flatten()
        .collect();

    assert_eq!(collected, data);
}

// -- HintReadterator tests --

/// WHY: Verify `next_bytes(Some(n))` limits buffer allocation to exactly `n`,
/// preventing overshoot when the inner reader's `batch_size` exceeds remaining bytes.
///
/// WHAT: Use a one-byte-per-read source with `batch_size=100` but `byte_cap=7`.
/// Without the hint, `LimitedBatchStreamReader` would request 100 bytes and
/// consume all 11. With the hint, it requests `remaining` each time.
#[test]
fn limited_batch_stream_reader_hint_prevents_overshoot() {
    let data = b"hello world";
    let batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(100);
    let limited = LimitedBatchStreamReader::new(batch, 7);

    let mut collected = Vec::new();
    for result in limited {
        match result {
            Ok(Data::Bytes(bytes)) => collected.extend(bytes),
            Ok(Data::Retry) => {}
            Err(e) => panic!("unexpected error: {e}"),
        }
    }

    assert_eq!(
        collected,
        &data[..7],
        "should only read 7 bytes, got {} bytes: {:?}",
        collected.len(),
        std::str::from_utf8(&collected)
    );
}

/// WHY: Same overshoot test for `LimitedEOFStreamReader`.
#[test]
fn limited_eof_stream_reader_hint_prevents_overshoot() {
    let data = b"hello world";
    let batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(100);
    let limited = LimitedEOFStreamReader::new(batch, 7);

    let mut collected = Vec::new();
    for result in limited {
        match result {
            Ok(Data::Bytes(bytes)) => collected.extend(bytes),
            Ok(Data::Retry) => {}
            Err(e) => {
                assert!(
                    e.to_string().contains("exceeds"),
                    "expected overshoot error, got: {e}"
                );
                break;
            }
        }
    }

    // With the hint, inner reader allocates exactly `remaining` bytes,
    // so we should hit exactly the cap without overshooting.
    assert_eq!(
        collected.len(),
        7,
        "should read exactly 7 bytes, got {}",
        collected.len()
    );
    assert_eq!(collected, &data[..7]);
}

/// WHY: Verify `next_bytes` directly with progressively shrinking hints
/// limits the buffer to the hint size.
///
/// WHAT: Call `BatchReader::next_bytes` with decreasing size hints
/// and confirm each buffer is capped to the hint.
#[test]
fn batch_reader_next_bytes_respects_hint() {
    let data = b"0123456789abcdef";
    let mut batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(100);

    let result = batch.next_bytes(Some(4)).unwrap().unwrap();
    match result {
        Data::Bytes(b) => assert_eq!(&b, b"0123", "hint=4 should read exactly 4 bytes"),
        Data::Retry => panic!("expected bytes"),
    }

    let result = batch.next_bytes(Some(3)).unwrap().unwrap();
    match result {
        Data::Bytes(b) => assert_eq!(&b, b"456", "hint=3 should read exactly 3 bytes"),
        Data::Retry => panic!("expected bytes"),
    }

    let result = batch.next_bytes(Some(1)).unwrap().unwrap();
    match result {
        Data::Bytes(b) => assert_eq!(&b, b"7", "hint=1 should read exactly 1 byte"),
        Data::Retry => panic!("expected bytes"),
    }
}

/// WHY: Verify that `next_bytes(None)` falls back to `batch_size`.
#[test]
fn batch_reader_next_bytes_none_uses_batch_size() {
    let data = b"0123456789";
    let mut batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(3);

    let result = batch.next_bytes(None).unwrap().unwrap();
    match result {
        Data::Bytes(b) => assert_eq!(&b, b"012", "None hint should use batch_size=3"),
        Data::Retry => panic!("expected bytes"),
    }

    let result = batch.next_bytes(None).unwrap().unwrap();
    match result {
        Data::Bytes(b) => assert_eq!(&b, b"345", "second call should use batch_size=3 again"),
        Data::Retry => panic!("expected bytes"),
    }
}

/// WHY: Verify that `next_bytes(Some(0))` returns `None` immediately,
/// preventing zero-byte allocations and infinite loops.
#[test]
fn batch_reader_next_bytes_zero_hint_returns_none() {
    let data = b"hello world";
    let mut batch = BatchReader::new(Cursor::new(data.to_vec())).batch_size(100);

    let result = batch.next_bytes(Some(0));
    assert!(result.is_none(), "hint=0 should return None immediately");
}

// -- IntoDataBytes trait tests --

#[test]
#[allow(deprecated)]
fn into_data_bytes_extension() {
    let batch = BatchReader::new(Cursor::new(b"test".to_vec()));
    let stream = BatchStreamReader::new(batch);

    let wrapped = stream.into_bytes();

    for result in wrapped {
        let bytes: Vec<u8> = result.unwrap();
        assert_ne!(bytes, [] as [u8; 0]);
    }
}

/// WHY: `LimitedBatchStreamReader` asked the inner reader for all the bytes that
/// remained of the cap, so a 16 MiB `Content-Length` body came out in pieces of
/// several MiB (one `read` took whatever the socket held) and every read
/// allocated and zeroed a buffer of the whole remainder. `batch_size` is the
/// largest piece a body hands out (spec 70 feature 70, E3: a relay that streams
/// holds one piece at a time).
///
/// WHAT: a source of 64 bytes, `batch_size = 8`, `byte_cap = 64`: no piece may be
/// longer than 8 bytes, and the pieces add up to the whole 64 bytes.
#[test]
fn limited_batch_stream_reader_pieces_never_pass_batch_size() {
    let data: Vec<u8> = (0..64u8).collect();
    let batch = BatchReader::new(Cursor::new(data.clone())).batch_size(8);
    let limited = LimitedBatchStreamReader::new(batch, 64);

    let mut collected = Vec::new();
    for result in limited {
        if let Data::Bytes(b) = result.unwrap() {
            assert!(
                b.len() <= 8,
                "a piece of {} bytes passes batch_size 8",
                b.len()
            );
            collected.extend_from_slice(&b);
        }
    }
    assert_eq!(collected, data);
}

/// WHY: `LimitedEOFStreamReader` had the same flaw: it asked for the whole
/// remainder of its cap (1 GiB for the client default), so every read of a
/// close-delimited body allocated and zeroed a buffer of that size.
///
/// WHAT: a source of 64 bytes, `batch_size = 8`, `byte_cap = 1 GiB`: each piece is
/// at most 8 bytes.
#[test]
fn limited_eof_stream_reader_pieces_never_pass_batch_size() {
    let data: Vec<u8> = (0..64u8).collect();
    let batch = BatchReader::new(Cursor::new(data.clone()))
        .batch_size(8)
        .eof_on_zero_read(true);
    let limited = LimitedEOFStreamReader::new(batch, 1024 * 1024 * 1024);

    let mut collected = Vec::new();
    for result in limited {
        if let Data::Bytes(b) = result.unwrap() {
            assert!(
                b.len() <= 8,
                "a piece of {} bytes passes batch_size 8",
                b.len()
            );
            collected.extend_from_slice(&b);
        }
    }
    assert_eq!(collected, data);
}

/// A read that stalls after some data is an error, never a silent end (#520).
///
/// The reader used to return `None` when it ran out of retries after data had
/// come. A body that stopped mid-way then looked complete to the caller.
#[test]
fn batch_reader_stall_after_data_is_an_error() {
    struct DataThenWouldBlock {
        sent: bool,
    }
    impl Read for DataThenWouldBlock {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.sent {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "blocked"));
            }
            self.sent = true;
            buf[..4].copy_from_slice(b"part");
            Ok(4)
        }
    }

    let reader = BatchReader::new(DataThenWouldBlock { sent: false }).max_consecutive_retries(3);
    let items: Vec<_> = reader.collect();
    assert!(
        matches!(items.first(), Some(Ok(Data::Bytes(b))) if b == b"part"),
        "the first item is the data"
    );
    let last = items.last().expect("the reader yields items");
    assert!(
        matches!(last, Err(e) if e.kind() == io::ErrorKind::WouldBlock),
        "a stall after data must end with an error, got {last:?}"
    );
}

// -- DataBytesUntilBlock tests (issue #1375) --

/// A retry is reported at once, never absorbed in a loop.
#[test]
fn data_bytes_until_block_reports_retry_without_polling_again() {
    use foundation_core::extensions::result_ext::BoxedError;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    struct RetryForever {
        polls: Arc<AtomicUsize>,
    }
    impl Iterator for RetryForever {
        type Item = Result<Data, BoxedError>;

        fn next(&mut self) -> Option<Self::Item> {
            let polls = self.polls.fetch_add(1, Ordering::SeqCst);
            assert!(
                polls < 10,
                "the wrapper polled the source again after a retry"
            );
            Some(Ok(Data::Retry))
        }
    }

    let polls = Arc::new(AtomicUsize::new(0));
    let mut wrapped = DataBytesUntilBlock::new(RetryForever {
        polls: Arc::clone(&polls),
    });

    match wrapped.next() {
        Some(Err(DataBytesError::WouldBlock)) => {}
        other => panic!("a retry must be visible at once, got {other:?}"),
    }
    assert_eq!(
        polls.load(Ordering::SeqCst),
        1,
        "one call must poll the source once"
    );
}
