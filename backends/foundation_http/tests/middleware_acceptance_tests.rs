//! Executable acceptance specification entry point for Story 01.

#![cfg(all(feature = "multi", unix))]

mod acceptance;
mod infra;

use std::io;
use std::sync::{Arc, Mutex, OnceLock};

use serial_test::serial;
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone)]
struct SharedLogBuffer(Arc<Mutex<Vec<u8>>>);

struct SharedLogWriter(Arc<Mutex<Vec<u8>>>);

impl io::Write for SharedLogWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("log buffer lock")
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for SharedLogBuffer {
    type Writer = SharedLogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        SharedLogWriter(Arc::clone(&self.0))
    }
}

fn global_log_buffer() -> &'static Arc<Mutex<Vec<u8>>> {
    static BUF: OnceLock<Arc<Mutex<Vec<u8>>>> = OnceLock::new();
    BUF.get_or_init(|| {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let _ = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .with_writer(SharedLogBuffer(Arc::clone(&buf)))
            .try_init();
        buf
    })
}

#[test]
#[serial]
fn route_params_are_preserved_in_request_extensions() {
    acceptance::scenario_route_params_preserved_in_request_extensions();
}

#[test]
#[serial]
fn cors_middleware_handles_preflight_and_response_headers() {
    acceptance::scenario_cors_injects_headers_on_normal_and_preflight_responses();
}

#[test]
#[serial]
fn compression_middleware_streams_gzip_responses() {
    acceptance::scenario_compression_streams_gzip_response();
}

#[test]
#[serial]
fn csrf_middleware_blocks_cross_site_and_allows_trusted_origins() {
    acceptance::scenario_csrf_blocks_cross_site_and_allows_trusted_origin();
}

#[test]
#[serial]
fn logger_middleware_logs_arrival_and_completion() {
    let buf = global_log_buffer();
    buf.lock().expect("log buffer lock").clear();

    acceptance::scenario_logger_logs_arrival_and_completion();

    let captured = String::from_utf8_lossy(&buf.lock().expect("log buffer lock")).to_string();
    assert!(
        captured.contains("GET /users/9/posts/log-check"),
        "missing request arrival log in:\n{captured}"
    );
    assert!(
        captured.contains("HTTP response completed")
            && captured.contains("status=200")
            && captured.contains("bytes_written=")
            && captured.contains("elapsed_ms="),
        "missing response completion log in:\n{captured}"
    );
}

#[test]
#[serial]
fn short_circuit_response_is_gzip_compressed() {
    acceptance::scenario_short_circuit_response_is_gzip_compressed();
}

#[test]
#[serial]
fn h1_concurrent_requests_isolate_per_request_ctx() {
    acceptance::scenario_h1_concurrent_requests_isolate_per_request_ctx();
}
