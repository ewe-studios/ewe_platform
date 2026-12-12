//! Tests for `HttpExchangeTask` — validate it yields `Head` + body chunks for
//! a real HTTP request, and that mapped output flows into pipes.

use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use foundation_core::url::Uri;
use foundation_core::valtron::{self, Stream, TaskIteratorExt, TaskStatus};
use foundation_netio::http::{HttpConnectionPool, HttpExchangeTask};
use foundation_netio::shared::client::request_task::{HttpExchange, HttpExchangePending};
use foundation_netio::shared::client::{ClientConfig, PreparedRequest, SystemDnsResolver};
use foundation_netio::shared::http::{
    pushable_request_body_with_depth, Extensions, SimpleHeaders, SimpleMethod, Status,
    DEFAULT_PUSHABLE_DEPTH,
};

/// Sender/receiver pair for a `(Status, SimpleHeaders)` pipe.
type HeadPipe = (
    foundation_core::valtron::PipeSender<(Status, SimpleHeaders)>,
    foundation_core::valtron::PipeReceiver<(Status, SimpleHeaders)>,
);

/// Raw TCP server that reads an HTTP/1.1 request and responds with `status + body`.
/// Returns the listening address so clients can connect.
fn raw_http_serve(status: u16, body: &'static str) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let body_bytes = body.as_bytes().to_vec();
    std::thread::spawn(move || {
        if let Some(stream) = listener.incoming().next() {
            let mut stream = stream.expect("accept");
            let mut buf = [0u8; 4096];
            let _n = stream.read(&mut buf).unwrap_or(0);
            let response = format!(
                "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body_bytes.len()
            );
            let mut out = response.into_bytes();
            out.extend_from_slice(&body_bytes);
            let _ = stream.write_all(&out);
        }
    });
    addr
}

/// Raw TCP server that answers without a `Connection` header, so the response
/// allows the client to keep the connection for another request.
fn raw_http_serve_keep_alive(status: u16, body: &'static str) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let body_bytes = body.as_bytes().to_vec();
    std::thread::spawn(move || {
        if let Some(stream) = listener.incoming().next() {
            let mut stream = stream.expect("accept");
            let mut buf = [0u8; 4096];
            let _n = stream.read(&mut buf).unwrap_or(0);
            let response = format!(
                "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\n\r\n",
                body_bytes.len()
            );
            let mut out = response.into_bytes();
            out.extend_from_slice(&body_bytes);
            let _ = stream.write_all(&out);
        }
    });
    addr
}

/// Build a `PreparedRequest` for a given URL + method.
fn request_to(method: SimpleMethod, url: &str) -> PreparedRequest {
    let (pushable, body_stream) = pushable_request_body_with_depth(DEFAULT_PUSHABLE_DEPTH);
    let _sender = pushable.into_sender();
    PreparedRequest {
        method,
        url: Uri::parse(url).expect("uri"),
        headers: {
            let mut h = SimpleHeaders::new();
            h.insert(
                foundation_netio::shared::http::SimpleHeader::HOST,
                vec!["127.0.0.1".to_string()],
            );
            h
        },
        body: body_stream,
        extensions: Extensions::new(),
        body_readiness: None,
    }
}

fn default_pool_and_config() -> (Arc<HttpConnectionPool<SystemDnsResolver>>, ClientConfig) {
    (
        Arc::new(HttpConnectionPool::default()),
        ClientConfig::default(),
    )
}

/// Test: `HttpExchangeTask` yields `Head` + `BodyChunk` for a 200 response.
#[test]
fn yields_head_then_body_then_exhausts() {
    let _guard = foundation_core::valtron::initialize_pool(80, Some(4));
    let addr = raw_http_serve(200, "hello world");
    let url = format!("http://127.0.0.1:{}/test", addr.port());
    let (pool, config) = default_pool_and_config();

    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, &url),
        config.max_redirects,
        pool,
        config,
    );
    let mut stream = valtron::execute(task, None).expect("execute");

    let mut saw_head = false;
    let mut body_bytes = Vec::new();

    for item in stream {
        match item {
            Stream::Next(HttpExchange::Head { status, .. }) => {
                assert_eq!(status, Status::OK);
                saw_head = true;
            }
            Stream::Next(HttpExchange::BodyChunk(b)) => {
                body_bytes.extend_from_slice(&b);
            }
            Stream::Next(HttpExchange::Failed(e)) => panic!("unexpected Failed: {e}"),
            _ => {}
        }
    }

    assert!(saw_head, "should have seen Head");
    assert!(!body_bytes.is_empty(), "should have received body bytes");
    assert_eq!(String::from_utf8_lossy(&body_bytes), "hello world");
}

/// Test: `HttpExchangeTask` yields `Failed` for a closed port.
#[test]
fn yields_failed_for_connection_refused() {
    let _guard = foundation_core::valtron::initialize_pool(81, Some(4));
    let (pool, config) = default_pool_and_config();

    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, "http://127.0.0.1:1/nothing"),
        config.max_redirects,
        pool,
        config,
    );
    let mut stream = valtron::execute(task, None).expect("execute");

    let mut saw_failed = false;
    for item in stream {
        if let Stream::Next(HttpExchange::Failed(_)) = item {
            saw_failed = true;
            break;
        }
    }
    assert!(saw_failed, "should have seen Failed for dead server");
}

/// Test: `map_ready` forwards `Head` and `BodyChunk` into pipes end-to-end.
#[test]
fn map_ready_into_pipes() {
    use foundation_core::valtron::TryRecvError;

    let _guard = foundation_core::valtron::initialize_pool(82, Some(4));
    let addr = raw_http_serve(200, "piped response body");
    let url = format!("http://127.0.0.1:{}/test", addr.port());
    let (pool, config) = default_pool_and_config();

    let (head_tx, head_rx): HeadPipe = foundation_core::valtron::Pipe::with_depth(1);
    let (recv_tx, recv_body): (
        foundation_core::valtron::PipeSender<Bytes>,
        foundation_core::valtron::PipeReceiver<Bytes>,
    ) = foundation_core::valtron::Pipe::with_depth(DEFAULT_PUSHABLE_DEPTH);

    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, &url),
        config.max_redirects,
        pool,
        config,
    )
    .map_ready(move |item| match item {
        HttpExchange::Head { status, headers } => {
            let _ = head_tx.try_send((status, headers));
        }
        HttpExchange::BodyChunk(bytes) => {
            let _ = recv_tx.try_send(bytes);
        }
        HttpExchange::Failed(_) => {}
    });

    // Drive to completion.
    let mut stream = valtron::execute(task, None).expect("execute");
    while stream.next().is_some() {}

    // Verify head pipe.
    match head_rx.try_recv() {
        Ok((status, _)) => assert_eq!(status, Status::OK),
        Err(TryRecvError::Closed) => panic!("head pipe closed without data"),
        Err(TryRecvError::Empty) => panic!("head pipe empty"),
    }

    // Verify body pipe.
    let mut body = Vec::new();
    while let Ok(b) = recv_body.try_recv() {
        body.extend_from_slice(&b);
    }
    assert!(!body.is_empty(), "should have received body bytes");
    assert_eq!(String::from_utf8_lossy(&body), "piped response body");
}

/// Test: `map_ready` closure runs on Head + `BodyChunk`, pipes receive data.
#[test]
fn map_ready_receives_both_head_and_body() {
    use foundation_core::valtron::TryRecvError;
    use std::sync::atomic::{AtomicBool, Ordering};

    let _guard = foundation_core::valtron::initialize_pool(83, Some(4));
    let addr = raw_http_serve(200, "map ready data");
    let url = format!("http://127.0.0.1:{}/test", addr.port());
    let (pool, config) = default_pool_and_config();

    let got_head = Arc::new(AtomicBool::new(false));
    let got_body = Arc::new(AtomicBool::new(false));
    let gh = got_head.clone();
    let gb = got_body.clone();

    let (head_tx, head_rx): HeadPipe = foundation_core::valtron::Pipe::with_depth(1);
    let (recv_tx, recv_body): (
        foundation_core::valtron::PipeSender<Bytes>,
        foundation_core::valtron::PipeReceiver<Bytes>,
    ) = foundation_core::valtron::Pipe::with_depth(DEFAULT_PUSHABLE_DEPTH);

    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, &url),
        config.max_redirects,
        pool,
        config,
    )
    .map_ready(move |item| match item {
        HttpExchange::Head { status, headers } => {
            gh.store(true, Ordering::SeqCst);
            let _ = head_tx.try_send((status, headers));
        }
        HttpExchange::BodyChunk(bytes) => {
            gb.store(true, Ordering::SeqCst);
            let _ = recv_tx.try_send(bytes);
        }
        HttpExchange::Failed(_) => {}
    });

    let mut stream = valtron::execute(task, None).expect("execute");
    while stream.next().is_some() {}

    assert!(
        got_head.load(Ordering::SeqCst),
        "map_ready should have received Head"
    );
    assert!(
        got_body.load(Ordering::SeqCst),
        "map_ready should have received BodyChunk"
    );

    // Verify data from pipes.
    let (status, _) = head_rx.try_recv().expect("head data");
    assert_eq!(status, Status::OK);
    let b = recv_body.try_recv().expect("body data");
    assert_eq!(String::from_utf8_lossy(&b), "map ready data");
}

/// Test: after `HttpExchangeTask` completes, the connection is returned to the
/// pool (not dropped/leaked).
#[test]
fn test_connection_returned_to_pool_after_exchange() {
    let _guard = foundation_core::valtron::initialize_pool(85, Some(4));
    let addr = raw_http_serve_keep_alive(200, "pool return test");
    let url = format!("http://127.0.0.1:{}/test", addr.port());
    let (pool, config) = default_pool_and_config();

    let host = "127.0.0.1";
    let port = addr.port();
    assert_eq!(
        pool.connection_count(host, port),
        0,
        "pool should be empty before request"
    );

    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, &url),
        config.max_redirects,
        pool.clone(),
        config,
    );
    let mut stream = valtron::execute(task, None).expect("execute");
    while stream.next().is_some() {}

    assert_eq!(
        pool.connection_count(host, port),
        1,
        "a keep-alive connection should return to the pool after the exchange"
    );
}

/// Test: a response with `Connection: close` does not put its socket back into
/// the pool. The next request on the same client would wait on the dead socket
/// until the response-head deadline.
#[test]
fn test_connection_close_is_not_pooled() {
    let _guard = foundation_core::valtron::initialize_pool(86, Some(4));
    let addr = raw_http_serve(200, "close test");
    let url = format!("http://127.0.0.1:{}/test", addr.port());
    let (pool, config) = default_pool_and_config();

    let host = "127.0.0.1";
    let port = addr.port();
    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, &url),
        config.max_redirects,
        pool.clone(),
        config,
    );
    let mut stream = valtron::execute(task, None).expect("execute");
    while stream.next().is_some() {}

    assert_eq!(
        pool.connection_count(host, port),
        0,
        "a Connection: close socket must not return to the pool"
    );
}

/// An HTTP/1.0 server closes after a response without a keep-alive token.
#[test]
fn consecutive_http10_exchanges_discard_closed_sockets() {
    let _guard = foundation_core::valtron::initialize_pool(87, Some(4));
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let server = std::thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        for body in ["first", "second"] {
            let (mut stream, _) = listener.accept().expect("accept a fresh connection");
            let mut reader = BufReader::new(&mut stream);
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).expect("read a request line"), 0);
                if line == "\r\n" {
                    break;
                }
            }
            write!(
                stream,
                "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .expect("write the response");
        }
    });
    let (pool, config) = default_pool_and_config();
    let url = format!("http://127.0.0.1:{port}/test");
    for expected in ["first", "second"] {
        let exchange = HttpExchangeTask::new(
            request_to(SimpleMethod::GET, &url),
            config.max_redirects,
            pool.clone(),
            config.clone(),
        );
        let mut body = Vec::new();
        for event in valtron::execute(exchange, None).expect("execute") {
            match event {
                Stream::Next(HttpExchange::Head { status, .. }) => assert_eq!(status, Status::OK),
                Stream::Next(HttpExchange::BodyChunk(bytes)) => body.extend_from_slice(&bytes),
                Stream::Next(HttpExchange::Failed(error)) => panic!("exchange failed: {error}"),
                _ => {}
            }
        }
        assert_eq!(body, expected.as_bytes());
        assert_eq!(pool.connection_count("127.0.0.1", port), 0);
    }
    server.join().expect("the two connections completed");
}

/// The compressed member can finish before the chunked message ends.
#[cfg(feature = "gzip")]
#[test]
fn exchange_waits_for_the_delayed_gzip_chunk_terminator() {
    repeat_gzip_exchange(true);
}

/// Framing uses the wire length even when decompression removes the public header.
#[cfg(feature = "gzip")]
#[test]
fn exchange_reuses_a_connection_after_fixed_length_gzip() {
    repeat_gzip_exchange(false);
}

#[cfg(feature = "gzip")]
fn repeat_gzip_exchange(chunked: bool) {
    use std::io::{BufRead, BufReader};

    fn read_head(reader: &mut impl BufRead) {
        loop {
            let mut line = String::new();
            assert_ne!(reader.read_line(&mut line).expect("request head reads"), 0);
            if line == "\r\n" {
                return;
            }
        }
    }

    let _guard = foundation_core::valtron::initialize_pool(89, Some(4));
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    let (first_finished, finish_signal) = std::sync::mpsc::channel();
    let server = std::thread::spawn(move || {
        let (socket, _) = listener.accept().expect("accept");
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("request deadline");
        let mut reader = BufReader::new(socket);
        read_head(&mut reader);

        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(b"first").expect("encode text");
        let payload = encoder.finish().expect("finish gzip member");
        let socket = reader.get_mut();
        if chunked {
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n",
                payload.len()
            )
            .expect("response head");
            socket.write_all(&payload).expect("compressed payload");
            socket.write_all(b"\r\n").expect("chunk separator");
            let _ = finish_signal.recv_timeout(Duration::from_millis(500));
            socket.write_all(b"0\r\n\r\n").expect("chunk terminator");
        } else {
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n",
                payload.len()
            )
            .expect("response head");
            socket.write_all(&payload).expect("compressed payload");
        }

        read_head(&mut reader);
        reader
            .get_mut()
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nsecond")
            .expect("second response");
    });

    let url = format!("http://{address}/test");
    let (pool, config) = default_pool_and_config();
    let read_response = || {
        let mut request = request_to(SimpleMethod::GET, &url);
        request.body = foundation_netio::shared::http::SendSafeBody::None;
        let task =
            HttpExchangeTask::new(request, config.max_redirects, pool.clone(), config.clone());
        let mut bytes = Vec::new();
        for item in valtron::execute(task, None).expect("execute exchange") {
            match item {
                Stream::Next(HttpExchange::BodyChunk(chunk)) => bytes.extend_from_slice(&chunk),
                Stream::Next(HttpExchange::Failed(error)) => return Err(error),
                _ => {}
            }
        }
        Ok(bytes)
    };

    assert_eq!(read_response().expect("first response"), b"first");
    let _ = first_finished.send(());
    assert_eq!(read_response().expect("second response"), b"second");
    server.join().expect("server completed");
}

/// A server that sends a chunked `200` head and keeps writing until a write
/// fails. It reports whether a write failed, which proves the client closed
/// the connection.
fn chunked_streaming_server() -> (std::net::SocketAddr, std::sync::mpsc::Receiver<bool>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let (closed_sender, closed_receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        if stream
            .write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            )
            .is_err()
        {
            let _ = closed_sender.send(true);
            return;
        }
        let mut closed = false;
        for _ in 0..400 {
            if stream.write_all(b"5\r\nabcde\r\n").is_err() {
                closed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = closed_sender.send(closed);
    });
    (addr, closed_receiver)
}

/// Cancelling the exchange closes the server's connection (issue #1838).
///
/// The exchange runs as a task on the valtron pool. Before the fix, dropping
/// the consumer left the task parked on the response read, so the server
/// could write to a connection that no one reads. The cancellation guard now
/// shuts the socket down, so the next server write fails.
#[test]
fn cancelling_the_exchange_closes_the_server_connection() {
    use foundation_netio::http::ExchangeCancellation;

    let _guard = foundation_core::valtron::initialize_pool(81, Some(4));
    let (address, closed) = chunked_streaming_server();
    let url = format!("http://127.0.0.1:{}/test", address.port());
    let (pool, config) = default_pool_and_config();
    let cancel = ExchangeCancellation::new();
    let task = HttpExchangeTask::new(
        request_to(SimpleMethod::GET, &url),
        config.max_redirects,
        pool,
        config,
    )
    .with_cancel(&cancel);
    let mut stream = valtron::execute(task, None).expect("execute");

    let mut saw_head = false;
    let mut chunks = 0;
    for item in stream.by_ref() {
        match item {
            Stream::Next(HttpExchange::Head { .. }) => saw_head = true,
            Stream::Next(HttpExchange::BodyChunk(_)) => chunks += 1,
            Stream::Next(HttpExchange::Failed(error)) => panic!("exchange failed: {error}"),
            _ => {}
        }
        if chunks >= 1 {
            break;
        }
    }
    assert!(saw_head, "the exchange yields the response head");
    assert_eq!(chunks, 1, "the exchange yields one body chunk");

    // The consumer leaves; the guard must close the socket.
    drop(stream);
    cancel.cancel();

    assert!(
        closed.recv_timeout(Duration::from_secs(5)).unwrap_or(false),
        "the server write must fail after the exchange is cancelled"
    );
}
