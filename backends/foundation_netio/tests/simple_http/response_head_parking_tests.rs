//! The async request must park while it waits for the response head.
//!
//! WHY: `NativeHttpClient::send_async` runs on a valtron worker. If the
//! response-head read blocks that worker, the pool starves under load, the
//! slow-poll watchdog warns, and a timed-out test binary can be killed
//! (issue #1392).
//!
//! WHAT: a raw Transmission Control Protocol (TCP) server reads the request,
//! waits, and only then writes the head and body. The test records the longest
//! single poll of `send_async`.
//!
//! HOW: a [`PollTimer`] wraps the send future. Each poll runs on a valtron
//! worker, the same place the watchdog measures. A parked head poll is
//! milliseconds; a blocking one is the server delay.

use std::future::Future;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use foundation_core::url::Uri;
use foundation_core::valtron::valtron_test;
use foundation_netio::http::NativeHttpClient;
use foundation_netio::shared::client::http_client::HttpClient;
use foundation_netio::shared::client::{PreparedRequest, SystemDnsResolver};
use foundation_netio::shared::http::{
    Extensions, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod,
};

/// How long the server waits before it writes the response head.
const HEAD_DELAY: Duration = Duration::from_millis(500);

/// The longest single poll a parked send may take: the slow-poll watchdog's
/// 100 ms line, so a poll that waits for the response head cannot pass.
const SLOW_POLL_LIMIT: Duration = Duration::from_millis(100);

fn get_request(url: &str) -> PreparedRequest {
    let uri = Uri::parse(url).expect("uri");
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

/// A server that reads the request, sleeps [`HEAD_DELAY`], then writes the head
/// and body.
fn serve_delayed_head() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    std::thread::spawn(move || {
        if let Some(stream) = listener.incoming().next() {
            let mut stream = stream.expect("accept");
            let mut request = [0_u8; 4096];
            let _read = stream.read(&mut request).unwrap_or(0);
            std::thread::sleep(HEAD_DELAY);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .expect("write the response");
            stream.flush().expect("flush the response");
        }
    });
    address
}

/// Record the longest single poll of a future.
struct PollTimer<F> {
    inner: Pin<Box<F>>,
    longest: Duration,
}

impl<F: Future> Future for PollTimer<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let started = Instant::now();
        let result = this.inner.as_mut().poll(cx);
        this.longest = this.longest.max(started.elapsed());
        result
    }
}

#[valtron_test(timeout = 30000)]
async fn async_response_head_parks_instead_of_blocking_a_worker() {
    let address = serve_delayed_head();
    let url = format!("http://127.0.0.1:{}/head", address.port());
    let client = NativeHttpClient::<SystemDnsResolver>::from_system();

    let mut timer = PollTimer {
        inner: Box::pin(client.send_async(get_request(&url))),
        longest: Duration::ZERO,
    };
    let response = (&mut timer).await;

    response.expect("the client must read the delayed response head");
    eprintln!("longest single poll: {:?}", timer.longest);
    assert!(
        timer.longest < SLOW_POLL_LIMIT,
        "one send poll held a worker for {:?}, the head needs {HEAD_DELAY:?}; \
         the poll must park instead of blocking",
        timer.longest
    );
}
