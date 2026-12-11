//! `RedactedHeaders` — credentials must never reach logs.
//!
//! Header logging previously wrote every value with `{:?}`, so a
//! `Bearer <token>` in `Authorization` (HuggingFace/OpenAI/Anthropic) landed in
//! plaintext wherever that tracing was enabled. `RedactedHeaders` renders the
//! map with sensitive values replaced by `[REDACTED]`.

use std::collections::BTreeMap;

use foundation_netio::shared::http::{RedactedHeaders, SimpleHeader, SimpleHeaders};

fn headers(pairs: Vec<(SimpleHeader, &str)>) -> SimpleHeaders {
    let mut m: SimpleHeaders = BTreeMap::new();
    for (k, v) in pairs {
        m.entry(k).or_default().push(v.to_string());
    }
    m
}

#[test]
fn authorization_value_is_redacted() {
    let h = headers(vec![
        (SimpleHeader::AUTHORIZATION, "Bearer hf_secretTOKENvalue123"),
        (SimpleHeader::CONTENT_TYPE, "application/json"),
    ]);
    let rendered = format!("{:?}", RedactedHeaders(&h));
    assert!(
        !rendered.contains("hf_secretTOKENvalue123"),
        "the token must not appear: {rendered}"
    );
    assert!(
        rendered.contains("[REDACTED]"),
        "value must be redacted: {rendered}"
    );
    // Non-sensitive headers still render their value.
    assert!(
        rendered.contains("application/json"),
        "content-type must still be visible: {rendered}"
    );
}

#[test]
fn cookies_and_proxy_auth_are_redacted() {
    let h = headers(vec![
        (SimpleHeader::COOKIE, "session=abc123"),
        (SimpleHeader::SET_COOKIE, "session=abc123; HttpOnly"),
        (SimpleHeader::PROXY_AUTHORIZATION, "Basic dXNlcjpwYXNz"),
    ]);
    let rendered = format!("{:?}", RedactedHeaders(&h));
    for secret in ["abc123", "dXNlcjpwYXNz"] {
        assert!(
            !rendered.contains(secret),
            "secret '{secret}' leaked: {rendered}"
        );
    }
}

#[test]
fn custom_credential_headers_are_redacted() {
    let h = headers(vec![
        (SimpleHeader::Custom("x-api-key".into()), "sk-live-SECRET"),
        (SimpleHeader::Custom("x-auth-token".into()), "tok_SECRET"),
        (
            SimpleHeader::Custom("x-request-id".into()),
            "req-123-visible",
        ),
    ]);
    let rendered = format!("{:?}", RedactedHeaders(&h));
    assert!(
        !rendered.contains("sk-live-SECRET"),
        "api key leaked: {rendered}"
    );
    assert!(
        !rendered.contains("tok_SECRET"),
        "auth token leaked: {rendered}"
    );
    // A non-credential custom header stays visible.
    assert!(
        rendered.contains("req-123-visible"),
        "request id should not be redacted: {rendered}"
    );
}

#[test]
fn is_sensitive_classification() {
    assert!(SimpleHeader::AUTHORIZATION.is_sensitive());
    assert!(SimpleHeader::COOKIE.is_sensitive());
    assert!(SimpleHeader::Custom("X-Api-Key".into()).is_sensitive());
    assert!(!SimpleHeader::CONTENT_TYPE.is_sensitive());
    assert!(!SimpleHeader::Custom("x-trace-id".into()).is_sensitive());
}

#[test]
fn request_and_response_parser_traces_keep_credentials_private() {
    use foundation_core::io::ioutils::SharedByteBufferStream;
    use foundation_netio::shared::http::{HttpRequestReader, HttpResponseReader, SimpleHttpBody};
    use std::io::{Cursor, Write};
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);

    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let captured = Capture::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let header =
            "Authorization: Bearer synthetic-parser-sentinel\r\nContent-Length: 1\r\n\r\na";
        let request = format!("POST /test HTTP/1.1\r\n{header}");
        let response = format!("HTTP/1.1 200 OK\r\n{header}");
        let stream = SharedByteBufferStream::rwrite(Cursor::new(request.into_bytes()));
        assert!(HttpRequestReader::new(stream, SimpleHttpBody::default()).all(|part| part.is_ok()));
        let stream = SharedByteBufferStream::rwrite(Cursor::new(response.into_bytes()));
        assert!(HttpResponseReader::new(stream, SimpleHttpBody::default()).all(|part| part.is_ok()));
    });
    let logs = captured.0.lock().unwrap();
    let logs = std::str::from_utf8(&logs).unwrap();
    assert!(logs.contains("Parsed header"));
    assert!(!logs.contains("synthetic-parser-sentinel"));
}
