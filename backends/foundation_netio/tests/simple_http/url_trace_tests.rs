//! The request URL trace must not print a query value (issue #1390).
//!
//! WHY: a query can carry a token. `LoggerConfig::include_query = false` keeps
//! the request logger quiet, but the URL builder traced the whole target, so
//! the token still reached TRACE.
//!
//! WHAT: builds a parsed URL with a secret query value and asserts that no
//! captured trace line contains it. The path and the query key must still be
//! named, so the trace stays useful.

use foundation_netio::shared::http::SimpleUrl;

/// A token stands in for a secret. It must never reach a trace line.
const SECRET: &str = "synthetic-url-secret";

#[test]
fn path_strips_the_query() {
    let url = SimpleUrl::url_with_query(format!("/example/path?token={SECRET}&page=2"));
    assert_eq!(url.path(), "/example/path");
    assert_eq!(SimpleUrl::url_only("/plain").path(), "/plain");

    let mut without_query = SimpleUrl::url_only("/no-query");
    without_query.url = "/built?token=hidden".to_string();
    assert_eq!(without_query.path(), "/built");
}

#[tracing_test::traced_test]
#[test]
fn request_url_trace_never_prints_a_query_value() {
    let url = SimpleUrl::url_with_query(format!("/example?token={SECRET}"));
    assert_eq!(url.path(), "/example");
    let _ = url;

    logs_assert(|lines| {
        if let Some(line) = lines.iter().find(|line| line.contains(SECRET)) {
            return Err(format!("a trace line printed the query value: {line}"));
        }
        let traced: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|line| line.contains("request_path"))
            .collect();
        if traced.is_empty() {
            return Err("the request builder traced no path; the test proves nothing".to_string());
        }
        if !traced.iter().any(|line| line.contains("/example")) {
            return Err(format!("the trace must name the path: {traced:?}"));
        }
        if !traced.iter().any(|line| line.contains("token")) {
            return Err(format!("the trace must name the query key: {traced:?}"));
        }
        Ok(())
    });
}
