//! Verify blocking socket read timeouts after request head handoff and 100-continue.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use foundation_core::io::ioutils::ReadTimeoutOperations;
use foundation_core::url::Uri;
use foundation_core::valtron::valtron_test;
use foundation_netio::http::NativeHttpClient;
use foundation_netio::shared::client::http_client::HttpClient;
use foundation_netio::shared::client::{PreparedRequest, SystemDnsResolver};
use foundation_netio::shared::http::{
    Extensions, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, Status,
};
use futures_lite::StreamExt;

fn get_request(url: &str) -> PreparedRequest {
    let uri = Uri::parse(url).expect("parse uri");
    let host = match uri.port() {
        Some(port) => format!(
            "{}:{port}",
            uri.host_str().unwrap_or_else(|| "127.0.0.1".to_string())
        ),
        None => uri.host_str().unwrap_or_else(|| "127.0.0.1".to_string()),
    };
    let mut headers = SimpleHeaders::new();
    headers.insert(SimpleHeader::HOST, vec![host]);
    PreparedRequest {
        method: SimpleMethod::GET,
        url: uri,
        headers,
        body: SendSafeBody::None,
        extensions: Extensions::new(),
        body_readiness: None,
    }
}

fn spawn_delayed_server(head: &'static str, delay: Duration, body: &'static str) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
    let addr = listener.local_addr().expect("listener address");
    std::thread::spawn(move || {
        if let Some(stream) = listener.incoming().next() {
            let mut stream = stream.expect("accept client");
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            if !head.is_empty() {
                stream.write_all(head.as_bytes()).expect("write head");
                stream.flush().expect("flush head");
            }
            if !delay.is_zero() {
                std::thread::sleep(delay);
            }
            if !body.is_empty() {
                stream.write_all(body.as_bytes()).expect("write body");
                stream.flush().expect("flush body");
            }
        }
    });
    addr
}

fn client_with_split_timeouts() -> NativeHttpClient<SystemDnsResolver> {
    NativeHttpClient::with_expect_continue_timeout(SystemDnsResolver, Duration::from_millis(150))
        .read_timeout(Duration::from_secs(5))
}

#[valtron_test(timeout = 30_000)]
async fn send_detached_async_applies_blocking_body_read_timeout() {
    let client = client_with_split_timeouts();

    for async_reader in [false, true] {
        let addr = spawn_delayed_server(
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
            Duration::ZERO,
            "",
        );
        let target = format!("http://127.0.0.1:{}/ok", addr.port());
        let builder = client.get(&target).expect("build get request");
        let mut request = client.request(builder).expect("finalize request");
        if async_reader {
            request = request.with_async_body_reader();
        }
        let (response, conn, _pool) = request.send_detached_async().await.expect("send detached");
        assert_eq!(response.get_status(), Status::OK);
        let timeout = conn
            .stream()
            .get_current_read_timeout()
            .expect("read socket timeout");
        assert_eq!(timeout, Some(Duration::from_secs(5)));
    }
}

#[valtron_test(timeout = 30_000)]
async fn slow_sse_event_uses_read_timeout_not_expect_continue_timeout() {
    let addr = spawn_delayed_server(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\n\r\n",
        Duration::from_millis(400),
        "data: hello\n\n",
    );
    let client = client_with_split_timeouts();
    let reply = client
        .send_async(get_request(&format!(
            "http://127.0.0.1:{}/live",
            addr.port()
        )))
        .await
        .expect("open sse response");
    assert_eq!(reply.get_status(), Status::OK);
    let mut body = reply.take_async_body();
    let chunk = body
        .next()
        .await
        .expect("receive sse chunk")
        .expect("sse chunk ok");
    assert_eq!(chunk, b"hello\n");
}

#[valtron_test(timeout = 30_000)]
async fn slow_get_head_uses_response_head_timeout_not_expect_continue_timeout() {
    let addr = spawn_delayed_server(
        "",
        Duration::from_millis(400),
        "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
    );
    let client = client_with_split_timeouts();
    let reply = client
        .send_async(get_request(&format!(
            "http://127.0.0.1:{}/head",
            addr.port()
        )))
        .await
        .expect("receive delayed head");
    assert_eq!(reply.get_status(), Status::OK);
    let mut body = reply.take_async_body();
    let chunk = body
        .next()
        .await
        .expect("receive body chunk")
        .expect("body chunk ok");
    assert_eq!(chunk, b"ok");
}

#[valtron_test(timeout = 30_000)]
async fn post_with_expect_continue_restores_read_timeout_after_100_continue() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
    let addr = listener.local_addr().expect("listener address");
    std::thread::spawn(move || {
        if let Some(stream) = listener.incoming().next() {
            let mut stream = stream.expect("accept client");
            let mut buf = Vec::new();
            let mut tmp = [0u8; 4096];
            let head_end = loop {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break pos + 4;
                }
                let n = stream.read(&mut tmp).expect("read request head");
                assert!(n > 0, "eof before head");
                buf.extend_from_slice(&tmp[..n]);
            };
            let head = String::from_utf8_lossy(&buf[..head_end]).to_ascii_lowercase();
            assert!(head.contains("expect: 100-continue"));
            stream
                .write_all(b"HTTP/1.1 100 Continue\r\n\r\n")
                .expect("write 100 continue");
            stream.flush().expect("flush 100 continue");

            let mut body_len = buf.len() - head_end;
            while body_len < 5 {
                let n = stream.read(&mut tmp).expect("read request body");
                assert!(n > 0, "eof before body");
                body_len += n;
            }
            std::thread::sleep(Duration::from_millis(400));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .expect("write final response");
            stream.flush().expect("flush final response");
        }
    });

    let client = client_with_split_timeouts();
    let uri = Uri::parse(&format!("http://127.0.0.1:{}/upload", addr.port())).expect("parse uri");
    let mut headers = SimpleHeaders::new();
    headers.insert(SimpleHeader::HOST, vec![format!("127.0.0.1:{}", addr.port())]);
    headers.insert(SimpleHeader::CONTENT_LENGTH, vec!["5".to_string()]);
    let req = PreparedRequest {
        method: SimpleMethod::POST,
        url: uri,
        headers,
        body: SendSafeBody::Bytes(b"hello".to_vec()),
        extensions: Extensions::new(),
        body_readiness: None,
    };

    let reply = client.send_async(req).await.expect("receive post response");
    assert_eq!(reply.get_status(), Status::OK);
    let mut body = reply.take_async_body();
    let chunk = body
        .next()
        .await
        .expect("receive body chunk")
        .expect("body chunk ok");
    assert_eq!(chunk, b"ok");
}
