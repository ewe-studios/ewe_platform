//! Check the error output of the public Vault backend.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::time::Duration;

use foundation_auth::keystore::{KmsBackend, VaultTransitBackend};
use foundation_compact::crypto::SecureBytes;
use foundation_core::valtron::valtron_test;
use foundation_netio::HttpClientBuilder;

#[valtron_test(threads = 2)]
async fn a_vault_http_error_does_not_expose_response_values() {
    let response_body = r#"{"errors":["test-only private key marker"]}"#;
    let listener = TcpListener::bind("127.0.0.1:0").expect("listen for the request");
    let addr = listener.local_addr().expect("listener address");
    let server = std::thread::spawn(move || respond_with_error(&listener, response_body));
    let backend = VaultTransitBackend::new(
        format!("http://{addr}"),
        "ewe-test".to_string(),
        SecureBytes::new(b"test-only token".to_vec()),
        HttpClientBuilder::new().build(),
    );

    let error = backend
        .encrypt(b"test-only data key", b"record:ca:1")
        .await
        .expect_err("the service returns HTTP 400");
    server.join().expect("the local service responds");
    assert!(error.to_string().contains("HTTP 400"));
    assert!(!error.to_string().contains("private key marker"));
    assert!(!format!("{error:?}").contains("private key marker"));
}

fn respond_with_error(listener: &TcpListener, body: &str) {
    let (mut stream, _) = listener.accept().expect("accept the request");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("set the request read timeout");
    let mut input = BufReader::new(&mut stream);
    let mut line = String::new();
    let mut content_length = 0;
    loop {
        line.clear();
        let read = input
            .read_line(&mut line)
            .expect("read the request headers");
        assert_ne!(read, 0, "the request ended before its headers");
        if line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().expect("content length");
            }
        }
    }
    std::io::copy(&mut input.take(content_length), &mut std::io::sink())
        .expect("read the request body");
    write!(
        stream,
        "HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .expect("send the error response");
}
