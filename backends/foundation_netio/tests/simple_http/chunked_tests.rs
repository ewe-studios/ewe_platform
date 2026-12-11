//! Tests for HTTP chunked transfer encoding body reader.
//!
//! These tests verify that chunked encoding correctly parses HTTP/1.1 chunked
//! transfer encoding without including CRLF markers in the actual data.

#![allow(clippy::naive_bytecount)]

use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_netio::shared::http::{ChunkedData, SimpleHeaders, SimpleHttpChunkIterator};
use std::io::Cursor;

/// Test: Multi-chunk JSON body - verifies CRLFs are not included in data.
///
/// This test creates a valid HTTP chunked response containing JSON data
/// split across multiple chunks. If the CRLF after each chunk's data is
/// not properly consumed, the output will contain extra newlines.
#[test]
fn test_chunked_json_no_crlf_in_data() {
    let chunk1_data = b"{\"users\": [";
    let chunk2_data = b"{\"id\": 1, \"name\": \"Alice\"}";
    let chunk3_data = b"]}";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\r\n", chunk1_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk1_data);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend(format!("{:x}\r\n", chunk2_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk2_data);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend(format!("{:x}\r\n", chunk3_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk3_data);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Ok(ChunkedData::Trailers(_)) => {}
            Err(e) => panic!("Chunk iterator error: {e}"),
        }
    }

    let expected = b"{\"users\": [{\"id\": 1, \"name\": \"Alice\"}]}";

    assert_eq!(
        &collected_bytes, expected,
        "Chunked data should not include CRLF markers"
    );

    for (i, byte) in collected_bytes.iter().enumerate() {
        assert_ne!(
            *byte, b'\r',
            "Found carriage return at position {i} - CRLF not properly stripped"
        );
    }
}

/// Test: Verify exact byte-for-byte output matches input content.
///
/// This test sends known content through the chunked encoder and verifies
/// the output is exactly what was sent, with no extra characters.
#[test]
fn test_chunked_exact_content_preservation() {
    let test_content = b"{\"message\": \"hello\\nworld\", \"count\": 42}";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\r\n", test_content.len()).as_bytes());
    raw_response.extend_from_slice(test_content);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    assert_eq!(
        &collected_bytes, test_content,
        "Output must exactly match input content"
    );
}

/// Test: Multiple small chunks - catches CRLF accumulation issues.
///
/// When many small chunks are used, any failure to consume CRLFs will
/// accumulate and cause increasingly corrupted output.
#[test]
fn test_many_small_chunks() {
    let chunks: Vec<&[u8]> = vec![b"{\"", b"key", b"\":", b"\"", b"value", b"\"", b"}"];

    let mut raw_response = Vec::new();

    for chunk_data in &chunks {
        raw_response.extend(format!("{:x}\r\n", chunk_data.len()).as_bytes());
        raw_response.extend_from_slice(chunk_data);
        raw_response.extend_from_slice(b"\r\n");
    }

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    let expected: Vec<u8> = chunks.iter().flat_map(|c| c.iter().copied()).collect();

    assert_eq!(&collected_bytes, &expected, "Multi-chunk output corrupted");

    let cr_count = collected_bytes.iter().filter(|&&b| b == b'\r').count();
    assert_eq!(cr_count, 0, "Found {cr_count} stray CR characters");
}

/// Test: Chunk with embedded newlines in content.
///
/// Verifies that newlines that are part of the actual content are preserved,
/// while HTTP framing CRLFs are stripped.
#[test]
fn test_chunked_content_with_embedded_newlines() {
    let content = b"{\"lines\": [\"line1\n\", \"line2\n\", \"line3\"]}";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\r\n", content.len()).as_bytes());
    raw_response.extend_from_slice(content);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    assert_eq!(
        &collected_bytes, content,
        "Content with embedded newlines should be preserved exactly"
    );

    let newline_count = collected_bytes.iter().filter(|&&b| b == b'\n').count();
    assert_eq!(
        newline_count, 2,
        "Should have exactly 2 LF from JSON content"
    );

    let cr_count = collected_bytes.iter().filter(|&&b| b == b'\r').count();
    assert_eq!(cr_count, 0, "Should have no CR characters in output");
}

/// Test: Empty chunk followed by non-empty chunk.
///
/// Edge case: a chunk with size > 0 but the parsing might have issues
/// with CRLF consumption between chunks.
#[test]
fn test_chunk_boundary_crlf_consumption() {
    let chunk1 = b"first";
    let chunk2 = b"second";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\r\n", chunk1.len()).as_bytes());
    raw_response.extend_from_slice(chunk1);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend(format!("{:x}\r\n", chunk2.len()).as_bytes());
    raw_response.extend_from_slice(chunk2);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();
    let mut chunk_count = 0;

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                chunk_count += 1;
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    assert_eq!(chunk_count, 2, "Should have received exactly 2 data chunks");

    let expected = b"firstsecond";
    assert_eq!(
        &collected_bytes, expected,
        "Chunk boundaries should not introduce extra characters"
    );
}

// ============================================================================
// LF-Only Chunked Encoding Tests (GCP Discovery API compatibility)
// ============================================================================
// These tests verify handling of non-standard LF-only line endings used by
// GCP Discovery API. RFC 7230 requires CRLF, but GCP sends LF-only terminators.

/// Test: GCP-style LF-only chunk terminators.
///
/// GCP Discovery API sends chunked responses with LF-only (\n) instead of
/// proper CRLF (\r\n). This test verifies the parser handles this correctly.
#[test]
fn test_gcp_lf_only_chunk_terminators() {
    let chunk1_data = b"{\"apis\": [";
    let chunk2_data = b"{\"name\": \"compute\"}";
    let chunk3_data = b"]}";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\n", chunk1_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk1_data);
    raw_response.extend_from_slice(b"\n");

    raw_response.extend(format!("{:x}\n", chunk2_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk2_data);
    raw_response.extend_from_slice(b"\n");

    raw_response.extend(format!("{:x}\n", chunk3_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk3_data);
    raw_response.extend_from_slice(b"\n");

    raw_response.extend_from_slice(b"0\n\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Ok(ChunkedData::Trailers(_)) => {}
            Err(e) => panic!("Chunk iterator error: {e}"),
        }
    }

    let expected = b"{\"apis\": [{\"name\": \"compute\"}]}";

    assert_eq!(
        &collected_bytes, expected,
        "LF-only chunked data should not include line terminators"
    );

    for (i, byte) in collected_bytes.iter().enumerate() {
        assert_ne!(
            *byte, b'\r',
            "Found CR at position {i} - corruption in LF-only parsing"
        );
    }
}

/// Test: Multiple chunks with LF-only terminators.
///
/// Stresses the LF-only handling with many small chunks to catch
/// cumulative corruption from improper line ending consumption.
#[test]
fn test_lf_only_multi_chunk() {
    let chunks: Vec<&[u8]> = vec![
        b"{\"",
        b"key",
        b"\":",
        b"\"",
        b"value\nwith\nnewlines",
        b"\"",
        b"}",
    ];

    let mut raw_response = Vec::new();

    for chunk_data in &chunks {
        raw_response.extend(format!("{:x}\n", chunk_data.len()).as_bytes());
        raw_response.extend_from_slice(chunk_data);
        raw_response.extend_from_slice(b"\n");
    }

    raw_response.extend_from_slice(b"0\n\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    let expected: Vec<u8> = chunks.iter().flat_map(|c| c.iter().copied()).collect();

    assert_eq!(
        &collected_bytes, &expected,
        "LF-only multi-chunk output corrupted"
    );

    let expected_newline_count = expected.iter().filter(|&&b| b == b'\n').count();
    let actual_newline_count = collected_bytes.iter().filter(|&&b| b == b'\n').count();
    assert_eq!(
        actual_newline_count, expected_newline_count,
        "Embedded newlines should be preserved"
    );
}

/// Test: Mixed CRLF and LF terminators in same stream.
///
/// Some servers may use inconsistent line endings. The parser should
/// handle both CRLF and LF terminators within the same response.
#[test]
fn test_mixed_crlf_and_lf() {
    let chunk1_data = b"first";
    let chunk2_data = b"second";
    let chunk3_data = b"third";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\r\n", chunk1_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk1_data);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend(format!("{:x}\n", chunk2_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk2_data);
    raw_response.extend_from_slice(b"\n");

    raw_response.extend(format!("{:x}\r\n", chunk3_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk3_data);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    let expected = b"firstsecondthird";
    assert_eq!(&collected_bytes, expected, "Mixed CRLF/LF output corrupted");
}

/// Test: CR bytes *inside* chunk data are content and must survive.
///
/// Chunk data is opaque octets — the chunk-size says how many bytes belong to
/// the chunk, and CRLF only delimits the framing around it. A CR in the data is
/// therefore payload, not a protocol artifact.
///
/// This test previously asserted the opposite: the parser stripped every CR from
/// chunk data (a workaround for stray CRs in GCP Discovery API JSON). That
/// silently corrupted every binary chunked body. Docker's multiplexed log stream
/// is the concrete case — the frame header carries the payload length, so a
/// 13-byte log line puts a literal 0x0D there; stripping it desynchronised the
/// frame and the log came back empty. Text payloads with stray CRs are the
/// caller's problem to clean, not the transport's to guess at.
///
/// See: `specifications/11-foundation-deployment/features/05-gcp-cloud-run-cli-provider/CR_BYTE_INVESTIGATION.md`
#[test]
fn test_chunk_data_cr_preserved() {
    let chunk1_data = b"line1\rline2";
    let chunk2_data = b"line3";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\n", chunk1_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk1_data);
    raw_response.extend_from_slice(b"\n");

    raw_response.extend(format!("{:x}\n", chunk2_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk2_data);
    raw_response.extend_from_slice(b"\n");

    raw_response.extend_from_slice(b"0\n\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Err(e) => panic!("Chunk iterator error: {e}"),
            _ => {}
        }
    }

    let expected = b"line1\rline2line3";
    assert_eq!(
        &collected_bytes, expected,
        "chunk data must round-trip byte-for-byte, CR included"
    );

    let cr_count = collected_bytes.iter().filter(|&&b| b == b'\r').count();
    assert_eq!(
        cr_count, 1,
        "the CR that was in the payload must still be there (found {cr_count})"
    );
}

/// Test: LF-only chunked encoding with streaming buffer refills.
///
/// This test uses a small buffer capacity to force buffer refills during
/// chunk parsing. This reproduces the bug where stray \r characters appear
/// in the output when buffer boundaries interact with LF-only line endings.
///
/// GCP Discovery API sends LF-only chunk framing, and this test verifies
/// the parser handles it correctly even with streaming buffer management.
#[test]
fn test_gcp_lf_only_with_streaming_buffer() {
    let mut raw_response = Vec::new();

    for i in 0..100 {
        let chunk_data = format!("Chunk {i} data with some content to make it longer\n");
        raw_response.extend(format!("{:x}\n", chunk_data.len()).as_bytes());
        raw_response.extend_from_slice(chunk_data.as_bytes());
        raw_response.extend_from_slice(b"\n");
    }

    raw_response.extend_from_slice(b"0\n\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell_with_capacity(256, cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();
    let mut chunk_count = 0;

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                chunk_count += 1;
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Ok(ChunkedData::Trailers(_)) => {}
            Err(e) => panic!("Chunk iterator error: {e}"),
        }
    }

    assert_eq!(chunk_count, 100, "Should have received 100 chunks");

    let cr_count = collected_bytes.iter().filter(|&&b| b == b'\r').count();
    assert_eq!(
        cr_count, 0,
        "Found {cr_count} stray CR characters in streaming output"
    );

    let output_str = String::from_utf8_lossy(&collected_bytes);
    for i in 0..100 {
        let expected_chunk = format!("Chunk {i} data with some content to make it longer\n");
        assert!(
            output_str.contains(&expected_chunk),
            "Chunk {i} data corrupted or missing"
        );
    }
}

/// Test: Verify CR stripping doesn't affect normal content.
///
/// This test ensures that the CR stripping logic doesn't corrupt
/// normal content that doesn't contain CR bytes.
#[test]
fn test_cr_stripping_no_op_on_clean_content() {
    let chunk1_data = b"{\"status\": \"ok\", \"count\": 42}";

    let mut raw_response = Vec::new();

    raw_response.extend(format!("{:x}\r\n", chunk1_data.len()).as_bytes());
    raw_response.extend_from_slice(chunk1_data);
    raw_response.extend_from_slice(b"\r\n");

    raw_response.extend_from_slice(b"0\r\n\r\n");

    let cursor = Cursor::new(raw_response);
    let stream = SharedByteBufferStream::ref_cell(cursor);

    let headers = SimpleHeaders::new();
    let mut iterator = SimpleHttpChunkIterator::new(vec![], headers, stream);

    let mut collected_bytes = Vec::new();

    for result in &mut iterator {
        match result {
            Ok(ChunkedData::Data(data, _)) => {
                collected_bytes.extend_from_slice(&data);
            }
            Ok(ChunkedData::DataEnded) => break,
            Ok(ChunkedData::Trailers(_)) => {}
            Err(e) => panic!("Chunk iterator error: {e}"),
        }
    }

    assert_eq!(
        &collected_bytes, chunk1_data,
        "Clean content should pass through unchanged"
    );

    let output_str = String::from_utf8_lossy(&collected_bytes);
    assert_eq!(output_str, "{\"status\": \"ok\", \"count\": 42}");
}

#[test]
fn completed_chunked_body_preserves_the_next_response() {
    use std::io::Read;

    for trailer in ["", "Result: accepted\r\n"] {
        let following = b"HTTP/1.1 204 No Content\r\n\r\n";
        let mut bytes = format!("1\r\nx\r\n0\r\n{trailer}\r\n").into_bytes();
        bytes.extend_from_slice(following);
        let mut stream = SharedByteBufferStream::rwrite(Cursor::new(bytes));
        let mut chunks = SimpleHttpChunkIterator::new(vec![], SimpleHeaders::new(), stream.clone());
        let chunks_read = chunks.by_ref().collect::<Result<Vec<_>, _>>().unwrap();
        assert!(chunks_read.contains(&ChunkedData::DataEnded));
        assert!(chunks.next().is_none());
        let mut remaining = Vec::new();
        stream.read_to_end(&mut remaining).unwrap();
        assert_eq!(remaining, following);
    }
}
