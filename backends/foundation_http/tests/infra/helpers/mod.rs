//! Low-level test helpers for HTTP wire inspection, gzip decoding, and contexts.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// Parsed raw HTTP/1.1 wire response.
#[derive(Clone, Debug)]
pub struct RawHttpResponse {
    pub status: u16,
    pub headers: HashMap<String, Vec<String>>,
    pub body: Vec<u8>,
}

/// Send one raw HTTP/1.1 request over TCP and read the full wire response.
///
/// The helper does not auto-decompress the body, so tests can verify raw
/// `Content-Encoding` wire bytes directly.
///
/// # Panics
/// Panics when the loopback connection or HTTP response framing fails.
#[must_use]
pub fn send_raw_http1(
    addr: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> RawHttpResponse {
    let mut stream = TcpStream::connect(addr).expect("connect to test HTTP server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("set read timeout");
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .expect("set write timeout");

    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n", addr.port());
    let mut has_connection = false;
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("connection") {
            has_connection = true;
        }
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    if !has_connection {
        request.push_str("Connection: close\r\n");
    }
    if !body.is_empty() {
        request.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    request.push_str("\r\n");

    stream
        .write_all(request.as_bytes())
        .expect("write request head");
    if !body.is_empty() {
        stream.write_all(body).expect("write request body");
    }
    stream.flush().expect("flush request");

    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);

    parse_raw_http1(&raw)
}

/// Parse raw HTTP/1.1 response bytes into status, headers, and decoded body.
///
/// Decodes HTTP/1.1 chunked transfer framing when `Transfer-Encoding: chunked`
/// is present, while keeping `Content-Encoding` bytes untouched.
///
/// # Panics
/// Panics when the response does not contain a valid HTTP/1.1 status line.
#[must_use]
pub fn parse_raw_http1(raw: &[u8]) -> RawHttpResponse {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("HTTP response must contain CRLF CRLF header terminator");
    let head_str = String::from_utf8_lossy(&raw[..split]);
    let body_raw = &raw[split + 4..];

    let mut lines = head_str.split("\r\n");
    let status_line = lines.next().expect("status line");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .expect("status code token")
        .parse()
        .expect("numeric status code");

    let mut headers: HashMap<String, Vec<String>> = HashMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers
                .entry(name.trim().to_ascii_lowercase())
                .or_default()
                .push(value.trim().to_string());
        }
    }

    let is_chunked = headers
        .get("transfer-encoding")
        .is_some_and(|vals| vals.iter().any(|v| v.to_ascii_lowercase().contains("chunked")));

    let body = if is_chunked {
        decode_chunked_body(body_raw)
    } else {
        body_raw.to_vec()
    };

    RawHttpResponse {
        status,
        headers,
        body,
    }
}

/// Decode HTTP/1.1 chunked transfer-encoded bytes.
#[must_use]
pub fn decode_chunked_body(mut input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(crlf) = input.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_str = std::str::from_utf8(&input[..crlf])
            .expect("chunk size utf8")
            .split(';')
            .next()
            .unwrap_or("")
            .trim();
        let size = usize::from_str_radix(size_str, 16).expect("hex chunk size");
        input = &input[crlf + 2..];
        if size == 0 {
            break;
        }
        assert!(input.len() >= size, "truncated chunk body");
        out.extend_from_slice(&input[..size]);
        input = &input[size..];
        if input.starts_with(b"\r\n") {
            input = &input[2..];
        }
    }
    out
}

/// Decompress gzip bytes into raw bytes.
///
/// # Panics
/// Panics when the input is not valid gzip data.
#[must_use]
pub fn gunzip_bytes(compressed: &[u8]) -> Vec<u8> {
    let mut decoder = flate2::read::GzDecoder::new(compressed);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .expect("valid gzip compressed payload");
    out
}
