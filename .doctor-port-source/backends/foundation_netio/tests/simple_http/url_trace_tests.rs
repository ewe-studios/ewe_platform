//! The request URL trace must not print a query value (issue #1390).
//!
//! WHY: a query can carry a token. `LoggerConfig::include_query = false` keeps
//! the request logger quiet, but the URL builder traced the whole target, so
//! the token still reached TRACE.
//!
//! WHAT: builds a parsed URL with a secret query value and asserts that no
//! captured trace line contains it. The path and the query key must still be
//! named, so the trace stays useful.
//!
//! HOW: a scoped `tracing` subscriber captures the output on this test thread.
//! It never installs a global dispatcher, so a parallel test cannot make the
//! capture abort (issue #1414).

use std::io::Write;
use std::sync::{Arc, Mutex};

use foundation_netio::shared::http::SimpleUrl;

/// A token stands in for a secret. It must never reach a trace line.
const SECRET: &str = "synthetic-url-secret";

/// An in-memory trace sink shared with the test that reads it.
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Capture {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[test]
fn path_strips_the_query() {
    let url = SimpleUrl::url_with_query(format!("/example/path?token={SECRET}&page=2"));
    assert_eq!(url.path(), "/example/path");
    assert_eq!(SimpleUrl::url_only("/plain").path(), "/plain");

    let mut without_query = SimpleUrl::url_only("/no-query");
    without_query.url = "/built?token=hidden".to_string();
    assert_eq!(without_query.path(), "/built");
}

#[test]
fn request_url_trace_never_prints_a_query_value() {
    // `Capture` owns a shared buffer that only this test reads.
    let captured: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(Capture(Arc::clone(&captured)))
        .finish();

    let url = tracing::subscriber::with_default(subscriber, || {
        SimpleUrl::url_with_query(format!("/example?token={SECRET}"))
    });
    assert_eq!(url.path(), "/example");

    // The subscriber is dropped when the scope ends, so the sink holds every
    // line this test wrote.
    let sink = captured.lock().unwrap();
    let logs = String::from_utf8_lossy(sink.as_slice()).into_owned();

    assert!(
        !logs.contains(SECRET),
        "a trace line printed the query value: {logs}"
    );
    let traced: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("request_path"))
        .collect();
    assert!(
        !traced.is_empty(),
        "the request builder traced no path; the test proves nothing"
    );
    assert!(
        traced.iter().any(|line| line.contains("/example")),
        "the trace must name the path: {traced:?}"
    );
    assert!(
        traced.iter().any(|line| line.contains("token")),
        "the trace must name the query key: {traced:?}"
    );
}
